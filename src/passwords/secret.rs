use std::cell::RefCell;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use zeroize::{Zeroize, Zeroizing};

use crate::config;

const LIFETIME: Duration = Duration::from_secs(7 * 24 * 60 * 60);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Store {
    Tpm,
    Keyring,
    Memory,
}

#[derive(Clone, Copy)]
pub enum Kind {
    Master,
    IndexKey,
    CookieKey,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Master => "poezibrowse-master.tpm2",
            Kind::IndexKey => "poezibrowse-index-key",
            Kind::CookieKey => "poezibrowse-cookie-key",
        }
    }

    fn file(self) -> PathBuf {
        dir().join(format!("{}.cred", self.name()))
    }

    fn may_use_keyring(self) -> bool {
        matches!(self, Kind::IndexKey | Kind::CookieKey)
    }
}

pub fn dir() -> PathBuf {
    config::data_dir().join("passwords")
}

fn run_with_input(program: &str, args: &[&str], input: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let sent = child.stdin.take()?.write_all(input).is_ok();
    let mut output = child.wait_with_output().ok()?;
    let result = Zeroizing::new(std::mem::take(&mut output.stdout));
    output.stderr.zeroize();
    (sent && output.status.success()).then_some(result)
}

fn into_string(bytes: Zeroizing<Vec<u8>>) -> Option<Zeroizing<String>> {
    let text = std::str::from_utf8(&bytes).ok()?;
    Some(Zeroizing::new(text.to_string()))
}

const CREDS: &str = "/usr/bin/systemd-creds";
const KEYRING: &str = "/usr/bin/secret-tool";

fn has_tpm() -> bool {
    Command::new(CREDS).args(["--quiet", "has-tpm2"]).stdin(Stdio::null())
        .stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

fn encrypt_args(kind: Kind) -> Vec<&'static str> {
    let mut args = vec!["--user", "--with-key=host+tpm2", "encrypt", "--name", kind.name()];
    if matches!(kind, Kind::Master) {
        args.push("--not-after=+7d");
    }
    args.extend(["-", "-"]);
    args
}

fn unseal(kind: Kind, data: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    run_with_input(CREDS, &["--user", "decrypt", "--name", kind.name(), "-", "-"], data)
}

// Prepare off the UI thread. Only the still-current unlock request may publish it.
pub struct Sealed(Kind, Zeroizing<Vec<u8>>);

pub fn seal(kind: Kind, value: &str) -> Option<Sealed> {
    if !has_tpm() || value.is_empty() { return None; }
    let data = run_with_input(CREDS, &encrypt_args(kind), value.as_bytes())?;
    if data.is_empty() || unseal(kind, &data)?.as_slice() != value.as_bytes() { return None; }
    Some(Sealed(kind, data))
}

impl Sealed {
    pub fn save(self) -> bool {
        let path = self.0.file();
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        if config::write_private(&temp, &self.1).and_then(|_| std::fs::rename(&temp, &path)).is_ok() {
            return true;
        }
        let _ = std::fs::remove_file(temp);
        false
    }
}

pub fn store(kind: Kind, value: &str) -> Store {
    if seal(kind, value).is_some_and(Sealed::save) { return Store::Tpm; }
    if !kind.may_use_keyring() { return Store::Memory; }
    let stored = run_with_input(KEYRING,
        &["store", "--label", "PoeziBrowse", "application", "poezibrowse", "kind", kind.name()], value.as_bytes());
    if stored.is_some() { Store::Keyring } else { Store::Memory }
}

pub fn load(kind: Kind) -> Option<Zeroizing<String>> {
    let file = kind.file();
    if file.is_file() {
        if matches!(kind, Kind::Master) && (!has_tpm() || file.metadata().ok()?.modified().ok()?.elapsed().ok()? >= LIFETIME) {
            return None;
        }
        // Do not discard encrypted data if a device or user service is temporarily unavailable.
        let data = std::fs::read(file).ok()?;
        return into_string(unseal(kind, &data)?);
    }
    if !kind.may_use_keyring() { return None; }
    into_string(run_with_input(KEYRING, &["lookup", "application", "poezibrowse", "kind", kind.name()], b"")?)
}

pub fn remove_master_files() {
    // Includes the pre-0.10.1 automatic systemd credential. The KDBX is never removed.
    let _ = std::fs::remove_file(Kind::Master.file());
    let _ = std::fs::remove_file(dir().join("poezibrowse-master.cred"));
}

pub fn clear_legacy_keyring() {
    let _ = Command::new(KEYRING)
        .args(["clear", "application", "poezibrowse", "kind", "poezibrowse-master"])
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

pub struct Cache {
    entries: RefCell<Vec<(&'static str, Zeroizing<String>, Instant)>>,
}

impl Cache {
    pub fn new() -> Cache {
        Cache { entries: RefCell::new(Vec::new()) }
    }

    pub fn put(&self, kind: Kind, value: &str) {
        let mut entries = self.entries.borrow_mut();
        entries.retain(|(name, _, _)| *name != kind.name());
        entries.push((kind.name(), Zeroizing::new(value.to_string()), Instant::now()));
    }

    pub fn get(&self, kind: Kind) -> Option<Zeroizing<String>> {
        let mut entries = self.entries.borrow_mut();
        entries.retain(|(name, _, at)| *name != Kind::Master.name() || at.elapsed() < LIFETIME);
        entries.iter()
            .find(|(name, _, _)| *name == kind.name())
            .map(|(_, value, _)| value.clone())
    }

    pub fn clear(&self, kind: Kind) {
        self.entries.borrow_mut().retain(|(name, _, _)| *name != kind.name());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn master_requires_tpm_and_expires() {
        let args = encrypt_args(Kind::Master);
        for required in ["--user", "--with-key=host+tpm2", "--not-after=+7d"] {
            assert!(args.contains(&required));
        }
        assert!(!Kind::Master.may_use_keyring());
        assert_ne!(Kind::Master.name(), "poezibrowse-master");
        for key in [Kind::IndexKey, Kind::CookieKey] {
            assert!(key.may_use_keyring());
            assert!(!encrypt_args(key).contains(&"--not-after=+7d"));
        }
    }

    #[test]
    fn unavailable_tpm_never_produces_a_persistent_master() {
        if !has_tpm() { assert!(seal(Kind::Master, "synthetic-only").is_none()); }
    }

    #[test]
    fn cache_drops_expired_and_locked_entries() {
        let cache = Cache::new();
        cache.put(Kind::Master, "temporary");
        cache.entries.borrow_mut()[0].2 -= LIFETIME;
        assert!(cache.get(Kind::Master).is_none());
        assert!(cache.entries.borrow().is_empty());
        cache.put(Kind::Master, "temporary");
        cache.clear(Kind::Master);
        assert!(cache.get(Kind::Master).is_none());
    }
}
