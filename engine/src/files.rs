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

/// What Nivid makes from a Word file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Follow {
    /// The next file copy, with comments.
    Review,
    Final,
    Summary,
    Public,
}

const COPY: &str = " - Nivid file copy";
const DRAFT: &str = " - Final draft";
const SUMMARY: &str = " - Decision summary";
const PUBLIC: &str = " - Publish copy";

/// The name of the user's own file, without what Nivid added to it, and the number of the copy.
fn own_name(file: &Path) -> (String, Option<u32>) {
    let name = file.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    if let Some((own, n)) = name.rsplit_once(COPY)
        && let Some(n) = if n.is_empty() { Some(1) } else { n.trim().parse().ok() }
    {
        return (own.into(), Some(n));
    }
    // Each of these can have a number behind it.
    let plain = name.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end();
    let own = [DRAFT, SUMMARY, PUBLIC].iter().find_map(|added| name.strip_suffix(added).or_else(|| plain.strip_suffix(added)));
    (own.unwrap_or(&name).into(), None)
}

/// The name for what is made from this file.
pub fn name_after(file: &Path, what: Follow) -> String {
    let (name, copy) = own_name(file);
    let next = match what {
        Follow::Review => format!("{name}{COPY}{}.docx", copy.map_or(String::new(), |n| format!(" {}", n.saturating_add(1)))),
        Follow::Final => format!("{name}{DRAFT}.docx"),
        Follow::Summary => format!("{name}{SUMMARY}.docx"),
        Follow::Public => format!("{name}{PUBLIC}.docx"),
    };
    // Never the name of the file itself, which stays as it is.
    match next.strip_suffix(".docx").filter(|n| file.file_stem().is_some_and(|f| f.to_string_lossy().eq_ignore_ascii_case(n))) {
        Some(same) => format!("{same} 2.docx"),
        None => next,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_do_not_grow_and_never_repeat_the_file() {
        let after = |file: &str, what| name_after(Path::new(file), what);
        assert_eq!(after("Chairs.docx", Follow::Review), "Chairs - Nivid file copy.docx");
        assert_eq!(after("Chairs - Nivid file copy.docx", Follow::Review), "Chairs - Nivid file copy 2.docx");
        assert_eq!(after("Chairs - Nivid file copy 2.docx", Follow::Final), "Chairs - Final draft.docx");
        assert_eq!(after("Chairs - Final draft.docx", Follow::Final), "Chairs - Final draft 2.docx");
        assert_eq!(after("Chairs - Final draft 2.docx", Follow::Review), "Chairs - Nivid file copy.docx");
        assert_eq!(after("Chairs - Final draft 2.docx", Follow::Public), "Chairs - Publish copy.docx");
        assert_eq!(after("Chairs - Publish copy.docx", Follow::Public), "Chairs - Publish copy 2.docx");
        assert_eq!(after("Bid 2026.docx", Follow::Summary), "Bid 2026 - Decision summary.docx");
    }
}
