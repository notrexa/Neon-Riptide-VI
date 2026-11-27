//! The title's hang watchdog, kept from ending a slow run
//! (`VICTORY_HANG_WATCHDOG=1` keeps it as it is).
//!
//! What the title does (game_scarlett_master.exe 1.0.2.1, image offsets):
//! a thread of its own (+0x2215a80 on) wakes once a second (`Sleep(1000)`
//! at +0x2215b06 and +0x2215cab) and looks at two things.
//!
//! - A heartbeat the game loop stores (+0x71b6338, a performance-counter
//!   time). Each second it has not moved, a count that starts at 30
//!   (`mov ebp, 1Eh`) goes down; at zero the thread calls the title's
//!   crash hook (+0x71b6348, when set) and writes a dword to address 0
//!   (+0x2215c35 and +0x2215da9): the 0xC0000005 "write 0x0" every crash
//!   report of a world run names.
//! - Each registered thread's time since it last checked in (a table at
//!   +0x6844a20, 64 entries of 0x48 bytes): one past the limit in xmm7
//!   (+0x6159e20) takes the same way out (+0x2215bdc).
//!
//! At the 0.5 to 3 frames a second of a world run on a modest PC, a frame
//! or a load step outlasts both: the title "crashes" a minute or two into
//! the world (1:40, 1:51, 2:07 in three runs on an RTX 3060 with 16 GB,
//! always at +0x2215c35), with nothing wrong but the frame rate.
//!
//! Here the three branches into the deliberate fault become two no-ops
//! each: the count runs on below zero (it wraps after 2^32 seconds) and the
//! thread check never fires. Everything else the thread does (its heartbeat
//! bookkeeping, the per-thread pings) is left as it was. Each site's bytes
//! are compared before anything is written; a site whose bytes differ is
//! left alone and said so (another build of the title).

/// A branch into the deliberate fault: its offset in the image, the bytes
/// around it (compared first) and where in them the 2-byte branch is.
pub struct Site {
    pub at: usize,
    pub bytes: &'static [u8],
    pub branch: usize,
    pub what: &'static str,
}

/// The three branches (game_scarlett_master.exe 1.0.2.1, image offsets).
pub const SITES: [Site; 3] = [
    // +0x2215bd8: vucomiss xmm8, xmm7 ; jae +0x2215c0c (a thread past the limit) ; inc rdi
    Site { at: 0x2215bd8, bytes: &[0xc5, 0x78, 0x2e, 0xc7, 0x73, 0x2e, 0x48, 0xff, 0xc7], branch: 4, what: "thread check" },
    // +0x2215c6e: dec ebp ; je +0x2215c76 (count at zero) ; mov ebx, ebp ; jmp
    Site { at: 0x2215c6e, bytes: &[0xff, 0xcd, 0x74, 0x04, 0x89, 0xeb, 0xeb, 0xcb], branch: 2, what: "heartbeat count (first loop)" },
    // +0x2215d82: dec ebp ; je +0x2215d8a (count at zero) ; mov eax, ebp ; jmp
    Site { at: 0x2215d82, bytes: &[0xff, 0xcd, 0x74, 0x04, 0x89, 0xe8, 0xeb, 0x2d], branch: 2, what: "heartbeat count (second loop)" },
];

/// The switch: on unless `VICTORY_HANG_WATCHDOG=1` (the title's own
/// watchdog kept).
pub fn asked() -> bool {
    std::env::var("VICTORY_HANG_WATCHDOG").map_or(true, |v| v.trim() != "1")
}

/// What became of a site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Patched {
    Done,
    /// Its bytes are not the ones expected: left alone.
    Differs,
    Failed(&'static str),
}

/// The bytes a site holds once patched: its branch made two `nop`s.
pub fn patched_bytes(site: &Site) -> Vec<u8> {
    let mut out = site.bytes.to_vec();
    out[site.branch..site.branch + 2].copy_from_slice(&[0x90, 0x90]);
    out
}

/// Turns each branch of `sites` in the image of `size` bytes at `base` into
/// no-ops. What became of each, said in the log too.
///
/// # Safety
/// The image stays mapped and no thread runs its code yet.
#[cfg(windows)]
pub unsafe fn apply(base: usize, size: usize, sites: &[Site]) -> Vec<Patched> {
    use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
    use windows_sys::Win32::System::Memory::{PAGE_EXECUTE_READWRITE, VirtualProtect};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    sites
        .iter()
        .map(|site| {
            let done = (|| {
                if site.branch + 2 > site.bytes.len() || site.at.checked_add(site.bytes.len()).is_none_or(|end| end > size) {
                    return Patched::Failed("outside the image");
                }
                let at = base + site.at;
                // SAFETY: inside the mapped image (checked above).
                let there = unsafe { std::slice::from_raw_parts(at as *const u8, site.bytes.len()) };
                if there != site.bytes {
                    return Patched::Differs;
                }
                let branch = at + site.branch;
                let mut old = 0;
                // SAFETY: the branch's two bytes, made writable for this and
                // put back; nothing runs them yet.
                unsafe {
                    if VirtualProtect(branch as *const _, 2, PAGE_EXECUTE_READWRITE, &mut old) == 0 {
                        return Patched::Failed("Windows would not make it writable");
                    }
                    std::ptr::copy_nonoverlapping([0x90u8, 0x90].as_ptr(), branch as *mut u8, 2);
                    VirtualProtect(branch as *const _, 2, old, &mut old);
                    FlushInstructionCache(GetCurrentProcess(), branch as *const _, 2);
                }
                Patched::Done
            })();
            let offset = format_args!("{:#x}", site.at + site.branch);
            match done {
                Patched::Done => tracing::info!(site = %offset, what = site.what, "hang watchdog: the title's deliberate crash on a slow frame turned off"),
                Patched::Differs => tracing::warn!(site = %offset, what = site.what, "hang watchdog: not patched, the title's bytes there are not the ones expected (another build?)"),
                Patched::Failed(why) => tracing::warn!(site = %offset, what = site.what, why, "hang watchdog: not patched"),
            }
            done
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_site_turns_a_short_branch_into_two_nops() {
        for site in &SITES {
            let b = site.bytes[site.branch];
            // jae rel8 or je rel8, aimed forward at the fault's call
            assert!(b == 0x73 || b == 0x74, "{}: {b:#x}", site.what);
            assert!((site.bytes[site.branch + 1] as i8) > 0, "{}", site.what);
            let p = patched_bytes(site);
            assert_eq!(&p[site.branch..site.branch + 2], &[0x90, 0x90]);
            assert_eq!(p.len(), site.bytes.len());
            assert_eq!(p[..site.branch], site.bytes[..site.branch]);
            assert_eq!(p[site.branch + 2..], site.bytes[site.branch + 2..]);
        }
    }
}
