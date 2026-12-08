//! SigmaOS-user-configs — per-user configuration tree inventory.
//!
//! Scans ~/.config (and friends) for app config dirs, counts files,
//! sizes, and flags large/duplicated trees. Inspired by
//! xdg-user-dirs + dconf-backed config conventions.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct DirStats {
    pub path: PathBuf,
    pub files: u64,
    pub bytes: u64,
    pub newest: Option<std::time::SystemTime>,
}

/// Recursively gather stats for each direct child of `root`.
pub fn scan_root(root: &Path, max_depth: usize) -> Vec<DirStats> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(root) else {
        return out;
    };
    for ent in rd.flatten() {
        let p = ent.path();
        if !p.is_dir() {
            continue;
        }
        let mut st = DirStats {
            path: p.clone(),
            files: 0,
            bytes: 0,
            newest: None,
        };
        walk(&p, 0, max_depth, &mut st);
        out.push(st);
    }
    out.sort_by_key(|s| std::cmp::Reverse(s.bytes));
    out
}

fn walk(dir: &Path, depth: usize, max_depth: usize, st: &mut DirStats) {
    if depth >= max_depth {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for ent in rd.flatten() {
        let p = ent.path();
        let Ok(meta) = ent.metadata() else { continue };
        if meta.is_dir() {
            walk(&p, depth + 1, max_depth, st);
        } else if meta.is_file() {
            st.files += 1;
            st.bytes += meta.len();
            if let Ok(m) = meta.modified() {
                if st.newest.is_none_or(|n| m > n) {
                    st.newest = Some(m);
                }
            }
        }
    }
}

/// Categorize config dirs by naming convention.
pub fn categorize(name: &str) -> &'static str {
    let n = name.to_lowercase();
    if n.contains("autostart") {
        "session"
    } else if n.contains("gtk") || n.contains("qt") || n.contains("theme") {
        "appearance"
    } else if n.contains("mime") || n.contains("mimeapps") {
        "mime"
    } else if n.contains("keybind") || n.contains("shortcuts") || n.contains("cinnamon") {
        "desktop"
    } else if n.contains("pulse") || n.contains("pipewire") || n.contains("alsa") {
        "audio"
    } else if n.contains("git") || n.contains("cargo") || n.contains("npm") || n.contains("pip") {
        "dev"
    } else if n.contains("mozilla")
        || n.contains("chrom")
        || n.contains("brave")
        || n.contains("firefox")
    {
        "browser"
    } else {
        "other"
    }
}

/// Group stats by category.
pub fn by_category(stats: &[DirStats]) -> BTreeMap<&'static str, (u64, u64)> {
    let mut m: BTreeMap<&'static str, (u64, u64)> = BTreeMap::new();
    for s in stats {
        let e = m
            .entry(categorize(
                &s.path.file_name().unwrap_or_default().to_string_lossy(),
            ))
            .or_default();
        e.0 += s.files;
        e.1 += s.bytes;
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn scan_and_category() {
        let root = std::env::temp_dir().join("uc-test");
        fs::create_dir_all(root.join("gtk-3.0")).unwrap();
        fs::create_dir_all(root.join("autostart")).unwrap();
        fs::write(root.join("gtk-3.0/settings.ini"), "x".repeat(100)).unwrap();
        fs::write(root.join("autostart/a.desktop"), "y").unwrap();
        let s = scan_root(&root, 3);
        assert_eq!(s.len(), 2);
        assert_eq!(by_category(&s)["appearance"].1, 100);
        assert_eq!(by_category(&s)["session"].0, 1);
        fs::remove_dir_all(&root).ok();
    }
}
