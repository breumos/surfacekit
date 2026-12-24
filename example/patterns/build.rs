//! Rust skips a file that no `mod` line declares, without a warning. Inside `src/site`, where the
//! file tree is the site's structure, that would be a page that silently doesn't exist.

use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=src/site");

    let missing = undeclared(Path::new("src/site"));
    if !missing.is_empty() {
        for (file, line, parent) in &missing {
            println!("cargo:error={file} is not part of the site. Add `{line}` to {parent}.");
        }
        std::process::exit(1);
    }
}

fn undeclared(directory: &Path) -> Vec<(String, String, String)> {
    let parent = directory.join("mod.rs");
    let declared = fs::read_to_string(&parent).unwrap_or_default();
    let mut missing = Vec::new();

    let mut paths: Vec<_> = fs::read_dir(directory).into_iter().flatten().flatten().map(|entry| entry.path()).collect();
    paths.sort();

    for path in paths {
        let is_module = path.extension().is_some_and(|extension| extension == "rs") || path.join("mod.rs").exists();
        let Some(name) = path.file_stem().and_then(|name| name.to_str()).filter(|name| is_module && *name != "mod")
        else {
            continue;
        };

        let line = format!("mod {name};");
        if !declared.lines().any(|declaration| declaration.trim().trim_start_matches("pub ") == line) {
            missing.push((path.display().to_string(), line, parent.display().to_string()));
        }
        if path.is_dir() {
            missing.extend(undeclared(&path));
        }
    }

    missing
}
