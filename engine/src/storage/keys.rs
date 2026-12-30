//! The key of the storage, and who may use it. The key is random. It is never printed, and no
//! message says anything about it.

use std::collections::HashSet;
use std::fs::File;
use std::path::Path;
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

/// Protects the key for one person on one computer.
pub trait Guard {
    fn protect(&self, key: &[u8]) -> Result<Vec<u8>, String>;
    fn open(&self, kept: &[u8]) -> Result<Vec<u8>, String>;
}

/// The fewest characters of the password of a backup.
pub const PASSWORD_LETTERS: usize = 12;
pub(super) const KEY_BYTES: usize = 32;

pub(super) fn random<const N: usize>() -> Result<Zeroizing<[u8; N]>, String> {
    let mut out = Zeroizing::new([0u8; N]);
    getrandom::fill(out.as_mut_slice()).map_err(|_| "The computer gave no random numbers, so no key could be made.")?;
    Ok(out)
}

/// What opens a file of the storage.
pub(super) enum Secret {
    Key(Zeroizing<Vec<u8>>),
    /// A password, or a recovery code.
    Words(Zeroizing<String>),
}

impl Secret {
    /// As SQLCipher reads it. A key in this form is used as it is; words go through its key derivation.
    pub(super) fn pragma(&self) -> Zeroizing<String> {
        match self {
            Secret::Key(k) => Zeroizing::new(format!("x'{}'", *hex(k))),
            // The word in front keeps a password from ever being read as a bare key.
            Secret::Words(w) => Zeroizing::new(format!("nivid:{}", **w)),
        }
    }
}

pub(super) fn hex(bytes: &[u8]) -> Zeroizing<String> {
    let mut out = Zeroizing::new(String::with_capacity(bytes.len() * 2));
    for b in bytes {
        for n in [b >> 4, b & 15] {
            out.push(char::from_digit(n.into(), 16).expect("below 16"));
        }
    }
    out
}

/// Letters and digits that are not mixed up on paper: no I, L, O and U.
const LETTERS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const CODE_LETTERS: usize = 32;

/// A new recovery code: 160 random bits, in 8 groups of 4.
pub(super) fn new_code() -> Result<Zeroizing<String>, String> {
    let bytes = random::<CODE_LETTERS>()?;
    let mut out = Zeroizing::new(String::with_capacity(CODE_LETTERS + 7));
    for (n, b) in bytes.iter().enumerate() {
        if n > 0 && n % 4 == 0 {
            out.push('-');
        }
        out.push(LETTERS[usize::from(b % 32)] as char);
    }
    Ok(out)
}

/// One of the 8 groups of a code, and what somebody typed for it.
pub(crate) fn same_group(code: &str, number: usize, typed: &str) -> bool {
    let plain = |s: &str| s.chars().filter(|c| !c.is_whitespace()).map(|c| match c.to_ascii_uppercase() {
        'O' => '0',
        'I' | 'L' => '1',
        c => c,
    }).collect::<String>();
    code.split('-').nth(number).is_some_and(|g| plain(g) == plain(typed))
}

/// The code as it was made, from what somebody typed. None: it cannot be a code.
pub(super) fn read_code(typed: &str) -> Option<Zeroizing<String>> {
    let mut out = Zeroizing::new(String::with_capacity(CODE_LETTERS));
    for c in typed.chars().filter(|c| !c.is_whitespace() && *c != '-').take(CODE_LETTERS + 1) {
        out.push(match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            c if c.is_ascii() && LETTERS.contains(&(c as u8)) => c,
            _ => return None,
        });
    }
    (out.len() == CODE_LETTERS).then_some(out)
}

/// A new file that only this person can read. Never one that is there, and never through a link.
pub(super) fn private(to: &Path) -> std::io::Result<File> {
    let mut how = std::fs::OpenOptions::new();
    how.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut how, 0o600);
    how.open(to)
}

/// Writes a small file completely, or not at all.
pub(super) fn write_whole(to: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let chance = random::<4>().map_err(std::io::Error::other)?;
    let part = to.with_extension(format!("{}.tmp", *hex(chance.as_slice())));
    let mut f = private(&part)?;
    let written = f.write_all(bytes).and_then(|()| f.sync_all());
    drop(f);
    written.and_then(|()| std::fs::rename(&part, to)).inspect_err(|_| {
        let _ = std::fs::remove_file(&part);
    })
}

/// A password as it is used: accents have one form only, however the keyboard makes them. One
/// that Nivid made can be typed like a recovery code.
pub(super) fn password(typed: &str) -> Zeroizing<String> {
    read_code(typed).unwrap_or_else(|| Zeroizing::new(typed.nfc().collect()))
}

/// Why this password is too easy to guess. Whoever finds a backup can try as often as they like.
pub(super) fn too_weak(typed: &str) -> Option<String> {
    const COMMON: [&str; 8] = ["password", "passwort", "qwerty", "qwertyuiop", "administrator", "welcome", "letmein", "iloveyou"];
    const KEYBOARD: &str = "qwertyuiop asdfghjkl zxcvbnm 1qaz2wsx3edc4rfv5tgb6yhn7ujm";
    let letters: Vec<char> = typed.nfc().flat_map(char::to_lowercase).collect();
    if letters.len() < PASSWORD_LETTERS {
        return Some(format!("The password needs at least {PASSWORD_LETTERS} characters."));
    }
    let different = letters.iter().collect::<HashSet<_>>().len();
    let repeats = (1..=letters.len() / 2).any(|n| letters.iter().zip(&letters[n..]).all(|(a, b)| a == b));
    let beside = |w: &[char]| KEYBOARD.contains(&w.iter().collect::<String>());
    let steps = letters.windows(2).filter(|w| (w[0] as u32).abs_diff(w[1] as u32) <= 1 || beside(w)).count();
    let only: String = letters.iter().filter(|c| c.is_alphabetic()).collect();
    let common = COMMON.iter().any(|w| only.replace(w, "").is_empty() && !only.is_empty());
    // One word with a year or a sign, such as a name: few letters, and all of them together.
    let kinds = letters.chunk_by(|a, b| a.is_alphabetic() == b.is_alphabetic()).count();
    let one_word = kinds <= 3 && only.chars().count() < PASSWORD_LETTERS;
    (one_word || different < 6 || repeats || steps * 4 >= (letters.len() - 1) * 3 || common).then(|| "This password is too easy to guess. Use several words that do not belong together.".into())
}

/// Where no account can protect the key, such as on a Mac: the recovery code is asked each time.
pub struct CodeOnly;

impl Guard for CodeOnly {
    fn protect(&self, _: &[u8]) -> Result<Vec<u8>, String> {
        Ok(Vec::new())
    }

    fn open(&self, _: &[u8]) -> Result<Vec<u8>, String> {
        Err("Only the recovery code opens this storage.".into())
    }
}

/// The Windows account of the person who is signed in (DPAPI). Not for other users of the computer.
#[cfg(windows)]
pub struct WindowsAccount;

#[cfg(windows)]
impl Guard for WindowsAccount {
    fn protect(&self, key: &[u8]) -> Result<Vec<u8>, String> {
        dpapi(key, true).ok_or_else(|| "Windows could not protect the key of the storage.".into())
    }

    fn open(&self, kept: &[u8]) -> Result<Vec<u8>, String> {
        dpapi(kept, false).ok_or_else(|| "This Windows account cannot open the storage.".into())
    }
}

#[cfg(windows)]
fn dpapi(data: &[u8], protect: bool) -> Option<Vec<u8>> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData};
    let from = CRYPT_INTEGER_BLOB { cbData: u32::try_from(data.len()).ok()?, pbData: data.as_ptr().cast_mut() };
    let mut to = CRYPT_INTEGER_BLOB { cbData: 0, pbData: null_mut() };
    // SAFETY: `from` points to `data`, which lives through the call, and Windows only reads it.
    // Windows fills `to` with memory of its own, which is copied, cleared and freed once below.
    unsafe {
        let done = if protect {
            CryptProtectData(&from, null(), null(), null(), null(), CRYPTPROTECT_UI_FORBIDDEN, &mut to)
        } else {
            CryptUnprotectData(&from, null_mut(), null(), null(), null(), CRYPTPROTECT_UI_FORBIDDEN, &mut to)
        };
        if done == 0 || to.pbData.is_null() {
            return None;
        }
        let memory = std::slice::from_raw_parts_mut(to.pbData, to.cbData as usize);
        let out = memory.to_vec();
        zeroize::Zeroize::zeroize(memory);
        LocalFree(to.pbData.cast());
        Some(out)
    }
}
