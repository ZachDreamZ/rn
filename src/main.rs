use std::fs;
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut dry_run = false;
    let mut opt_args: Vec<String> = Vec::new();

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--dry-run" | "-n" => dry_run = true,
            "--help" | "-h" => {
                eprintln!("Usage: rn [options] <from> <to>");
                eprintln!("Batch rename files. Use * as wildcard.");
                eprintln!("  rn \"*.txt\" \"*.md\"       # Rename all .txt to .md");
                eprintln!("  rn \"IMG_*\" \"photo_*\"    # IMG_001 -> photo_001");
                eprintln!("  rn -n \"*.log\" \"*.bak\"   # Dry run (preview)");
                std::process::exit(0);
            }
            _ => opt_args.push(args[i].clone()),
        }
        i += 1;
    }

    if opt_args.len() < 2 {
        eprintln!("rn: requires <from> and <to> patterns");
        std::process::exit(1);
    }

    let from_pattern = &opt_args[0];
    let to_pattern = &opt_args[1];

    let (from_prefix, from_suffix) = split_pattern(from_pattern);
    let (to_prefix, to_suffix) = split_pattern(to_pattern);

    let cwd = Path::new(".");
    let entries = match fs::read_dir(cwd) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("rn: failed to read directory: {e}");
            std::process::exit(1);
        }
    };

    let mut renamed = 0;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if let Some(mid) = extract_mid(&name, &from_prefix, &from_suffix) {
            let new_name = format!("{}{}{}", to_prefix, mid, to_suffix);
            if dry_run {
                println!("{name} -> {new_name}");
            } else if let Err(e) = fs::rename(entry.path(), entry.path().with_file_name(&new_name)) {
                eprintln!("rn: failed to rename '{name}': {e}");
            } else {
                println!("{name} -> {new_name}");
                renamed += 1;
            }
        }
    }

    if dry_run {
        println!("(dry run, no files changed)");
    } else {
        println!("renamed {renamed} file(s)");
    }
}

fn split_pattern(pattern: &str) -> (&str, &str) {
    if let Some(pos) = pattern.find('*') {
        (&pattern[..pos], &pattern[pos + 1..])
    } else {
        (pattern, "")
    }
}

fn extract_mid(name: &str, prefix: &str, suffix: &str) -> Option<String> {
    if prefix.is_empty() && suffix.is_empty() {
        return None;
    }
    if !name.starts_with(prefix) {
        return None;
    }
    let after_prefix = &name[prefix.len()..];
    if suffix.is_empty() {
        return Some(after_prefix.to_string());
    }
    if !after_prefix.ends_with(suffix) {
        return None;
    }
    Some(after_prefix[..after_prefix.len() - suffix.len()].to_string())
}
