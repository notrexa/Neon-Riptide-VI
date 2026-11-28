//! Hardware detection through PowerShell/CIM (no extra crates needed).

use std::os::windows::process::CommandExt;
use std::process::Command;

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Debug, Default)]
pub struct Hardware {
    pub cpu: String,
    pub cores: u32,
    pub threads: u32,
    pub gpu: String,
    pub vram_gb: f32,
    pub driver: String,
    pub ram_gb: f32,
    pub ram_mhz: u32,
    pub avx2: bool,
}

const SCRIPT: &str = r#"
$ErrorActionPreference='SilentlyContinue'
$c=Get-CimInstance Win32_Processor|Select-Object -First 1
$g=Get-CimInstance Win32_VideoController|Where-Object {$_.Name -notmatch 'Basic|Virtual|Parsec'}|Select-Object -First 1
$v=Get-ItemProperty 'HKLM:\SYSTEM\ControlSet001\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0*'|Where-Object {$_.'HardwareInformation.qwMemorySize'}|Select-Object -First 1
$m=Get-CimInstance Win32_PhysicalMemory
[pscustomobject]@{
 cpu=$c.Name.Trim(); cores=[int]$c.NumberOfCores; threads=[int]$c.NumberOfLogicalProcessors
 gpu=$g.Name; driver=$g.DriverVersion
 vram=[double]$v.'HardwareInformation.qwMemorySize'
 ram=[double]($m|Measure-Object Capacity -Sum).Sum
 mhz=[int]($m|Select-Object -First 1).ConfiguredClockSpeed
}|ConvertTo-Json -Compress
"#;

pub fn detect() -> Hardware {
    let mut hw = Hardware {
        avx2: std::arch::is_x86_feature_detected!("avx2"),
        threads: std::thread::available_parallelism()
            .map(|n| n.get() as u32)
            .unwrap_or(0),
        ..Default::default()
    };
    let out = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let Ok(out) = out else { return hw };
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(&out.stdout) else {
        return hw;
    };
    let s = |k: &str| v[k].as_str().unwrap_or("").trim().to_string();
    let n = |k: &str| v[k].as_f64().unwrap_or(0.0);
    hw.cpu = s("cpu");
    hw.cores = n("cores") as u32;
    if n("threads") > 0.0 {
        hw.threads = n("threads") as u32;
    }
    hw.gpu = s("gpu");
    hw.driver = nvidia_driver(&s("driver"), &hw.gpu);
    hw.vram_gb = (n("vram") / 1073741824.0) as f32;
    hw.ram_gb = (n("ram") / 1073741824.0) as f32;
    hw.ram_mhz = n("mhz") as u32;
    hw
}

/// Windows reports NVIDIA drivers as e.g. 32.0.16.2114, which is 621.14.
fn nvidia_driver(win: &str, gpu: &str) -> String {
    if !gpu.to_ascii_lowercase().contains("nvidia") {
        return win.to_string();
    }
    let parts: Vec<&str> = win.split('.').collect();
    if parts.len() == 4 {
        let tail = format!("{}{}", parts[2], parts[3]);
        if tail.len() >= 5 {
            let t = &tail[tail.len() - 5..];
            return format!("{}.{}", &t[..3], &t[3..]);
        }
    }
    win.to_string()
}
