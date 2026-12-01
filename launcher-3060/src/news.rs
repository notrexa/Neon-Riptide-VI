//! The project's updates from GitHub, for the home page: the newest section
//! of GUNCELLEMELER.md and the latest commits of the public repository.
//! Fetched in the background with Windows' own curl.exe (no account, no
//! data of the user's sent), once at start and on "Yenile".

use crate::hw::CREATE_NO_WINDOW;
use std::os::windows::process::CommandExt;
use std::sync::{Arc, Mutex};

pub const REPO: &str = "notrexa/Neon-Riptide-VI";
pub const BRANCH: &str = "v4";

pub fn repo_url() -> String {
    format!("https://github.com/{REPO}")
}

pub fn notes_url() -> String {
    format!("https://github.com/{REPO}/blob/{BRANCH}/GUNCELLEMELER.md")
}

#[derive(Clone, Default)]
pub struct Commit {
    pub title: String,
    pub date: String,
    pub url: String,
}

#[derive(Clone, Default)]
pub enum News {
    #[default]
    Loading,
    Ready {
        /// The newest "## " section of GUNCELLEMELER.md, its heading first.
        notes: Vec<String>,
        commits: Vec<Commit>,
    },
    Failed(String),
}

pub type Shared = Arc<Mutex<News>>;

/// Fetches in a thread of its own; `done` repaints the window.
pub fn fetch(into: Shared, done: impl Fn() + Send + 'static) {
    *into.lock().unwrap() = News::Loading;
    std::thread::spawn(move || {
        let notes = get(&format!("https://raw.githubusercontent.com/{REPO}/{BRANCH}/GUNCELLEMELER.md"));
        let commits = get(&format!("https://api.github.com/repos/{REPO}/commits?sha={BRANCH}&per_page=6"));
        let news = match (notes, commits) {
            (Err(e), _) | (_, Err(e)) => News::Failed(e),
            (Ok(n), Ok(c)) => News::Ready { notes: newest_section(&n), commits: parse_commits(&c) },
        };
        *into.lock().unwrap() = news;
        done();
    });
}

fn get(url: &str) -> Result<String, String> {
    let out = std::process::Command::new("curl.exe")
        .args(["-s", "-f", "-L", "--max-time", "10", "-H", "User-Agent: NeonRiptideVI-launcher", url])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("curl.exe çalışmadı: {e}"))?;
    if !out.status.success() {
        return Err("GitHub'a ulaşılamadı (internet bağlantısını kontrol et)".into());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The lines of the first "## " section, without blank ones.
pub fn newest_section(md: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut inside = false;
    for line in md.lines() {
        if line.starts_with("## ") {
            if inside {
                break;
            }
            inside = true;
        }
        if inside && !line.trim().is_empty() {
            lines.push(line.trim_end().to_string());
        }
    }
    lines
}

fn parse_commits(json: &str) -> Vec<Commit> {
    let Ok(serde_json::Value::Array(list)) = serde_json::from_str(json) else { return Vec::new() };
    list.iter()
        .map(|c| Commit {
            title: c["commit"]["message"].as_str().unwrap_or("").lines().next().unwrap_or("").to_string(),
            date: c["commit"]["author"]["date"].as_str().unwrap_or("").get(..10).unwrap_or("").to_string(),
            url: c["html_url"].as_str().unwrap_or("").to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_section_is_taken() {
        let md = "# Güncellemeler\n\n## v2.3 · 30 Kasım\n\n### Launcher\n- yeni isim\n\n## v2.2\n- eski\n";
        assert_eq!(newest_section(md), vec!["## v2.3 · 30 Kasım", "### Launcher", "- yeni isim"]);
    }

    #[test]
    fn commits_are_read() {
        let json = r#"[{"html_url":"u","commit":{"message":"v2.3: rename\n\nbody","author":{"date":"2026-11-30T10:00:00Z"}}}]"#;
        let c = parse_commits(json);
        assert_eq!((c[0].title.as_str(), c[0].date.as_str(), c[0].url.as_str()), ("v2.3: rename", "2026-11-30", "u"));
    }
}
