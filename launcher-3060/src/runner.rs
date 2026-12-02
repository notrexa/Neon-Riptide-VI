//! Starts VIctory (play, shaders, warm) and streams its output.

use crate::hw::CREATE_NO_WINDOW;
use std::io::{BufRead, BufReader, Read};
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::Sender;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Task {
    Play,
    Shaders,
    Warm,
}

impl Task {
    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            Task::Play => "Oyun",
            Task::Shaders => "Shader derleme",
            Task::Warm => "Pipeline ısıtma",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    Out,
    Err,
    Launcher,
}

pub struct Line {
    pub stream: Stream,
    pub text: String,
}

pub fn spawn(
    emulator: &Path,
    args: &[String],
    env: &[(String, String)],
    tx: Sender<Line>,
    repaint: impl Fn() + Send + Clone + 'static,
) -> std::io::Result<Child> {
    let mut cmd = Command::new(emulator);
    cmd.args(args)
        .envs(env.iter().map(|(k, v)| (k.as_str(), v.as_str())))
        // Our own values must win over leftovers from a RUST_LOG in the shell.
        .env_remove("RUST_LOG")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW);
    if let Some(dir) = emulator.parent() {
        cmd.current_dir(dir);
    }
    let mut child = cmd.spawn()?;
    if let Some(out) = child.stdout.take() {
        pump(out, Stream::Out, tx.clone(), repaint.clone());
    }
    if let Some(err) = child.stderr.take() {
        pump(err, Stream::Err, tx, repaint);
    }
    Ok(child)
}

/// Spawns `emulator` detached from any pipes, sending stdout/stderr directly to `log_file`
/// (or NUL if unavailable) so closing the launcher never breaks the game's output handles.
pub fn spawn_detached(
    emulator: &Path,
    args: &[String],
    env: &[(String, String)],
    log_file: Option<std::fs::File>,
) -> std::io::Result<Child> {
    let mut cmd = Command::new(emulator);
    let (stdout, stderr) = match log_file {
        Some(f) => {
            let err = f.try_clone().map(Stdio::from).unwrap_or_else(|_| Stdio::null());
            (Stdio::from(f), err)
        }
        None => (Stdio::null(), Stdio::null()),
    };
    cmd.args(args)
        .envs(env.iter().map(|(k, v)| (k.as_str(), v.as_str())))
        .env_remove("RUST_LOG")
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(stderr)
        .creation_flags(CREATE_NO_WINDOW);
    if let Some(dir) = emulator.parent() {
        cmd.current_dir(dir);
    }
    cmd.spawn()
}

fn pump(
    r: impl Read + Send + 'static,
    stream: Stream,
    tx: Sender<Line>,
    repaint: impl Fn() + Send + 'static,
) {
    std::thread::spawn(move || {
        let mut r = BufReader::new(r);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match r.read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    let text = strip_ansi(
                        String::from_utf8_lossy(&buf).trim_end_matches(['\r', '\n']),
                    );
                    if text.trim() == "victory-key F1" {
                        crate::f1_arrived();
                    }
                    if tx.send(Line { stream, text }).is_err() {
                        break;
                    }
                    repaint();
                }
            }
        }
    });
}

/// Removes terminal colour sequences (ESC [ ... letter).
pub fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\u{1b}' {
            if it.peek() == Some(&'[') {
                it.next();
                for d in it.by_ref() {
                    if d.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}
