<h1 align="center"><code>rn</code> — batch rename files</h1>

```bash
rn "*.txt" "*.md"        # Rename all .txt to .md
rn "IMG_*" "photo_*"     # IMG_001 -> photo_001
rn -n "*.log" "*.bak"    # Dry run (preview)
```

## Install

```bash
cargo install --git https://github.com/ZachDreamZ/rn
```

## Usage

Uses `*` as a wildcard. Any file matching the source pattern gets renamed to the target pattern, preserving the middle segment.

```bash
rn "prefix_*" "newprefix_*"   # prefix_foo -> newprefix_foo
rn "*.tmp" "*.bak"             # file.tmp -> file.bak
rn --dry-run "*.txt" "*.md"    # Preview what would happen
```

MIT — built with [Rust](https://www.rust-lang.org)
