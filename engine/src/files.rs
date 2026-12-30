//! Files that Nivid writes for a person. The command line and the app write them the same way.

use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::path::Path;

/// A new file. One that is there is never touched.
pub fn write_new(to: &Path, bytes: &[u8]) -> Result<(), String> {
    write_with(OpenOptions::new(), to, bytes)
}

/// The same, for text that is not encrypted: only this person can read the file.
pub fn write_private(to: &Path, bytes: &[u8]) -> Result<(), String> {
    #[allow(unused_mut)]
    let mut how = OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut how, 0o600);
    write_with(how, to, bytes)
}

fn write_with(mut how: OpenOptions, to: &Path, bytes: &[u8]) -> Result<(), String> {
    how.write(true).create_new(true);
    let mut file = how.open(to).map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => format!("{} is already there. Give another name.", to.display()),
        _ => format!("Cannot write {}: {e}", to.display()),
    })?;
    file.write_all(bytes).map_err(|e| format!("Cannot write {}: {e}", to.display()))
}

/// For a place that has no links, such as a USB stick. A file that was only half written is taken away.
fn copy_new(to: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(to)?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    if written.is_err() {
        let _ = std::fs::remove_file(to);
    }
    written
}

/// Takes away what a power cut left in this folder. Only files with exactly the name that
/// `write_whole` gives, and not of today: another window can be writing now.
fn tidy(folder: &Path) {
    const DAY: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);
    for f in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = f.file_name();
        let id = name.to_str().and_then(|n| n.strip_prefix("~nivid-")?.strip_suffix(".tmp"));
        let ours = id.is_some_and(|id| id.len() == 16 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
        let old = || f.metadata().is_ok_and(|m| m.is_file() && m.modified().is_ok_and(|t| t.elapsed().is_ok_and(|age| age > DAY)));
        if ours && old() {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

/// Writes a file completely, or leaves everything as it was. One that is there is replaced only
/// with `replace`, which stands for the person's yes.
pub fn write_whole(to: &Path, bytes: &[u8], replace: bool) -> Result<(), String> {
    let there = || format!("{} is already there. Give another name.", to.display());
    match to.symlink_metadata() {
        Ok(m) if m.is_dir() => return Err(format!("{} is a folder. Give another name.", to.display())),
        Ok(_) if !replace => return Err(there()),
        _ => {}
    }
    let folder = to.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    if !folder.is_dir() {
        return Err(format!("The folder {} is not there. Choose another one.", folder.display()));
    }
    tidy(folder);
    let part = folder.join(format!("~nivid-{}.tmp", crate::storage::new_id()?));
    let made = OpenOptions::new().write(true).create_new(true).open(&part);
    let mut file = made.map_err(|e| format!("The folder {} cannot be written: {}. Choose another one.", folder.display(), e.kind()))?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let done = match written {
        Err(e) => Err(format!("The file cannot be written: {}. Nothing was changed.", e.kind())),
        // Somebody can have made the file meanwhile. A link never replaces one.
        Ok(()) if !replace => std::fs::hard_link(&part, to).or_else(|e| if e.kind() == ErrorKind::AlreadyExists { Err(e) } else { copy_new(to, bytes) }).map_err(|e| {
            if e.kind() == ErrorKind::AlreadyExists { there() } else { format!("The file cannot be written: {}.", e.kind()) }
        }),
        Ok(()) => std::fs::rename(&part, to).map_err(|_| format!("{} cannot be replaced. It may be open in another program, such as Word. Close it there and try again, or give another name. Nothing was changed.", to.display())),
    };
    let _ = std::fs::remove_file(&part);
    done
}
