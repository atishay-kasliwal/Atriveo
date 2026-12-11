//! Local data directory and single-instance guard.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};

const LOCK_FILE: &str = "instance.lock";

/// Create the per-user data directory, readable only by the current user on
/// Unix. Windows `%LOCALAPPDATA%` already inherits a per-user ACL.
pub fn prepare_data_dir(dir: PathBuf) -> std::io::Result<PathBuf> {
    fs::create_dir_all(&dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?;
    }
    Ok(dir)
}

pub enum InstanceGuard {
    /// This process holds the lock until it exits; the OS releases it on crash.
    Primary(#[allow(dead_code)] File),
    /// Another Atriveo process already holds the lock.
    AlreadyRunning,
    /// The lock could not be checked; continue but report it.
    Unchecked,
}

pub fn acquire_instance_lock(dir: &Path) -> InstanceGuard {
    let Ok(file) = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(LOCK_FILE))
    else {
        return InstanceGuard::Unchecked;
    };
    match file.try_lock() {
        Ok(()) => InstanceGuard::Primary(file),
        Err(TryLockError::WouldBlock) => InstanceGuard::AlreadyRunning,
        Err(TryLockError::Error(_)) => InstanceGuard::Unchecked,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_instance_is_detected_until_the_first_releases_its_lock() {
        let dir = std::env::temp_dir().join(format!("atriveo-lock-test-{}", std::process::id()));
        let dir = prepare_data_dir(dir).unwrap();
        let first = acquire_instance_lock(&dir);
        assert!(matches!(first, InstanceGuard::Primary(_)));
        assert!(matches!(
            acquire_instance_lock(&dir),
            InstanceGuard::AlreadyRunning
        ));
        drop(first);
        assert!(matches!(
            acquire_instance_lock(&dir),
            InstanceGuard::Primary(_)
        ));
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn data_directory_is_private_to_the_user() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("atriveo-dir-test-{}", std::process::id()));
        let dir = prepare_data_dir(dir).unwrap();
        assert_eq!(
            fs::metadata(&dir).unwrap().permissions().mode() & 0o777,
            0o700
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
