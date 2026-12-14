mod repl;

use serde_json::{json, Value};
use std::fs::{self, OpenOptions};
use std::io::{BufReader, Read, Write};
use std::path::Path;

const MAX_SOURCE: usize = 1024 * 1024;

fn source_path(raw: &str) -> Result<&Path, String> {
    let path = Path::new(raw);
    if !path.is_absolute() || path.extension().and_then(|s| s.to_str()) != Some("ject") {
        return Err("Choose an absolute .ject file.".into());
    }
    Ok(path)
}

fn read_source(path: &Path) -> Result<String, String> {
    let metadata = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !metadata.is_file() {
        return Err("Only regular .ject files are supported (not symbolic links).".into());
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // Don't follow an exchanged symlink or block on an exchanged FIFO.
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = options.open(path).map_err(|e| e.to_string())?;
    if !file.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("Not a regular file.".into());
    }
    let mut bytes = Vec::new();
    BufReader::new(file).take(MAX_SOURCE as u64 + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() > MAX_SOURCE {
        return Err("The file is larger than 1 MiB.".into());
    }
    let text = String::from_utf8(bytes).map_err(|_| "The file is not valid UTF-8.")?;
    if text.contains('\0') {
        return Err("The file contains binary data.".into());
    }
    Ok(text)
}

fn save_source(path: &Path, text: &str, expected: Option<&str>) -> Result<(), String> {
    if text.len() > MAX_SOURCE || text.contains('\0') {
        return Err("Save requires UTF-8 text without NUL and no larger than 1 MiB.".into());
    }
    let mut scratch = tempfile::NamedTempFile::new_in(path.parent().ok_or("Missing source folder.")?)
        .map_err(|e| e.to_string())?;
    scratch.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    if let Some(expected) = expected {
        let metadata = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
        if read_source(path)? != expected {
            return Err("File changed on disk. Save As to preserve both versions.".into());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let permissions = fs::Permissions::from_mode(metadata.permissions().mode() & 0o777);
            scratch.as_file().set_permissions(permissions).map_err(|e| e.to_string())?;
        }
        #[cfg(not(unix))]
        scratch.as_file().set_permissions(metadata.permissions()).map_err(|e| e.to_string())?;
        scratch.as_file().sync_all().map_err(|e| e.to_string())?;
        scratch.persist(path).map_err(|e| e.error.to_string())?;
    } else {
        scratch.as_file().sync_all().map_err(|e| e.to_string())?;
        scratch.persist_noclobber(path).map_err(|e| {
            if e.error.kind() == std::io::ErrorKind::AlreadyExists {
                "That filename already exists. Choose a new name.".into()
            } else {
                e.error.to_string()
            }
        })?;
    }
    Ok(())
}

fn call(function: &str, args: Vec<Value>, _host: *const ject_native::HostV1) -> Result<Value, String> {
    let arg = |index: usize| args.get(index).and_then(Value::as_str).ok_or("Expected a text argument.".to_string());
    let result = match function {
        "read" => source_path(arg(0)?).and_then(read_source).map(|text| json!({"ok": true, "text": text})),
        "save" => source_path(arg(0)?).and_then(|path| save_source(path, arg(1)?, args.get(2).and_then(Value::as_str)))
            .map(|_| json!({"ok": true})),
        "repl_start" | "repl_submit" | "repl_read" | "repl_stop" =>
            repl::call(function, args.first().and_then(Value::as_str).unwrap_or_default()),
        _ => return Err(format!("Unknown function {function}")),
    };
    Ok(result.unwrap_or_else(|message| json!({"ok": false, "message": message})))
}

ject_native::ject_plugin_v2!("jge", ["read", "save", "repl_start", "repl_submit", "repl_read", "repl_stop"], call);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_file_never_overwrites_an_existing_save_as_target() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("draft.ject");
        save_source(&path, "print 1\n", None).unwrap();
        assert!(save_source(&path, "surprise", None).is_err());
        assert_eq!(read_source(&path).unwrap(), "print 1\n");
    }

    #[test]
    fn detects_external_edits_and_replaces_exact_snapshots() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("draft.ject");
        save_source(&path, "# λ\r\n", None).unwrap();
        assert_eq!(read_source(&path).unwrap(), "# λ\r\n");
        assert!(save_source(&path, "new", Some("stale")).is_err());
        assert_eq!(read_source(&path).unwrap(), "# λ\r\n");
        save_source(&path, "new", Some("# λ\r\n")).unwrap();
        assert_eq!(read_source(&path).unwrap(), "new");
    }

    #[test]
    fn refuses_binary_and_oversized_input() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("draft.ject");
        assert!(save_source(&path, "\0", None).is_err());
        assert!(save_source(&path, &"x".repeat(MAX_SOURCE + 1), None).is_err());
        fs::write(&path, [0xff]).unwrap();
        assert!(read_source(&path).is_err());
    }
}
