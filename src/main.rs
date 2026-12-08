use std::path::Path;
use user_configs::*;

fn main() {
    let home = std::env::var("HOME").unwrap_or_default();
    let mut roots = vec![format!("{home}/.config")];
    for extra in [".local/share", ".cache"] {
        roots.push(format!("{home}/{extra}"));
    }
    for r in &roots {
        let stats = scan_root(Path::new(r), 4);
        let total: u64 = stats.iter().map(|s| s.bytes).sum();
        println!(
            "{r}: {} dirs, {:.1} MiB",
            stats.len(),
            total as f64 / 1048576.0
        );
        for (cat, (f, b)) in by_category(&stats) {
            println!("  {cat}: {f} files, {:.1} MiB", b as f64 / 1048576.0);
        }
        for s in stats.iter().take(5) {
            println!(
                "    {} — {} files, {:.1} MiB",
                s.path.file_name().unwrap().to_string_lossy(),
                s.files,
                s.bytes as f64 / 1048576.0
            );
        }
    }
}
