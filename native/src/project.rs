use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

const MAX_VISITS: usize = 3_000;
const MAX_FILES: usize = 600;
const MAX_DEPTH: usize = 8;

pub fn list(raw: &str) -> Result<Value, String> {
    let path = Path::new(raw);
    if !path.is_absolute() || raw.len() > 4096 {
        return Err("Choose an absolute project folder.".into());
    }
    let metadata = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !metadata.is_dir() {
        return Err("Choose a directory, not a file or symbolic link.".into());
    }
    let root = path.canonicalize().map_err(|e| e.to_string())?;
    let root_name = root.file_name().and_then(|n| n.to_str()).unwrap_or("Project");
    let mut pending = vec![(root.clone(), 0)];
    let mut result = Vec::new();
    let mut visits = 0;
    let mut truncated = false;
    'scan: while let Some((dir, depth)) = pending.pop() {
        // Skip directory aliases and never knowingly traverse outside the chosen root.
        if !dir.canonicalize().is_ok_and(|p| p == dir && p.starts_with(&root)) { continue; }
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) if dir == root => return Err(error.to_string()),
            Err(_) => { truncated = true; continue },
        };
        for entry in entries {
            if visits == MAX_VISITS || result.len() == MAX_FILES {
                truncated = true;
                break 'scan;
            }
            visits += 1;
            let Ok(entry) = entry else { truncated = true; continue };
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            if name.starts_with('.') || name.chars().any(char::is_control) { continue; }
            let Ok(kind) = entry.file_type() else { truncated = true; continue };
            let path: PathBuf = entry.path();
            if kind.is_dir() && !matches!(name, "target" | "node_modules") {
                if depth < MAX_DEPTH { pending.push((path, depth + 1)); } else { truncated = true; }
            } else if kind.is_file() && path.extension().and_then(|ext| ext.to_str()) == Some("ject") {
                let Some(relative) = path.strip_prefix(&root).ok().and_then(Path::to_str) else { continue };
                if path.to_str().is_some_and(|p| p.len() <= 4096) {
                    result.push((relative.to_owned(), path));
                }
            }
        }
    }
    result.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    let entries: Vec<_> = result.into_iter().map(|(name, path)| json!({"name":name,"path":path})).collect();
    Ok(json!({"ok":true,"root":root,"name":root_name,"files":entries,"truncated":truncated}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lists_sorted_sources_not_hidden_paths_or_links() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        for dir in ["src", "tests", ".git", "target"] { fs::create_dir(root.join(dir)).unwrap(); }
        for file in ["main.ject", "src/editor.ject", "tests/gui.ject", ".git/private.ject", "target/output.ject", "readme.md"] {
            fs::write(root.join(file), "print 1").unwrap();
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(root.join("main.ject"), root.join("alias.ject")).unwrap();
        let files = list(root.to_str().unwrap()).unwrap();
        let names = files["files"].as_array().unwrap().iter().map(|v| v["name"].as_str().unwrap()).collect::<Vec<_>>();
        assert_eq!(names, ["main.ject", "src/editor.ject", "tests/gui.ject"]);
    }
}
