//! OS restriction for the decoder helper process.
//!
//! macOS: `sandbox_init` with a deny-by-default profile, applied before any
//! untrusted bytes are parsed. Already-open stdin/stdout keep working; new
//! network connections, file opens and process launches are refused.
//! The API is old but still provided by libsystem_sandbox; if it fails the
//! helper exits without decoding.
//!
//! Other platforms: no restriction is implemented yet, so `SUPPORTED` is
//! false and previews are not generated at all (system-design.md: disable
//! the decoder rather than call an unrestricted process a sandbox).

#[cfg(target_os = "macos")]
pub const SUPPORTED: bool = true;
#[cfg(not(target_os = "macos"))]
pub const SUPPORTED: bool = false;

/// Deny everything; the helper only needs its already-open pipes and memory.
#[cfg(target_os = "macos")]
const PROFILE: &str = "(version 1)\n(deny default)\n(allow sysctl-read)\n";

#[cfg(target_os = "macos")]
/// Returns true when the restriction is in force.
pub fn restrict_current_process() -> bool {
    use std::ffi::{CStr, CString, c_char, c_int};
    unsafe extern "C" {
        fn sandbox_init(profile: *const c_char, flags: u64, errorbuf: *mut *mut c_char) -> c_int;
        fn sandbox_free_error(errorbuf: *mut c_char);
    }
    let Ok(profile) = CString::new(PROFILE) else {
        return false;
    };
    let mut error: *mut c_char = std::ptr::null_mut();
    // SAFETY: valid NUL-terminated profile; flags 0 = raw SBPL profile.
    let status = unsafe { sandbox_init(profile.as_ptr(), 0, &mut error) };
    if !error.is_null() {
        // SAFETY: error buffer returned by sandbox_init.
        let _message = unsafe { CStr::from_ptr(error) };
        unsafe { sandbox_free_error(error) };
    }
    status == 0
}

#[cfg(not(target_os = "macos"))]
/// Returns true when the restriction is in force.
pub fn restrict_current_process() -> bool {
    false
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    //! These tests re-run the test binary as a child that sandboxes itself
    //! and then probes what it can still do. The parent checks the result.
    use std::process::Command;

    const CHILD_ENV: &str = "ATRIVEO_SANDBOX_CHILD";

    fn child(mode: &str) -> Command {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "decoder::sandbox::tests::child_entry",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(CHILD_ENV, mode);
        command
    }

    /// Runs only inside the child process.
    #[test]
    fn child_entry() {
        let Ok(mode) = std::env::var(CHILD_ENV) else {
            return;
        };
        match mode.as_str() {
            "thumbnail" => super::super::helper_main(),
            probe => {
                let target = std::env::var("ATRIVEO_PROBE_TARGET").unwrap_or_default();
                // "control-*" probes skip the sandbox to prove the probe works.
                let probe = match probe.strip_prefix("control-") {
                    Some(unsandboxed) => unsandboxed,
                    None => {
                        assert!(super::restrict_current_process(), "sandbox applies");
                        probe
                    }
                };
                let allowed = match probe {
                    "network" => std::net::TcpStream::connect(target.as_str()).is_ok(),
                    "read-file" => std::fs::read(&target).is_ok(),
                    "write-file" => std::fs::write(&target, b"x").is_ok(),
                    "spawn" => Command::new("/bin/echo").output().is_ok(),
                    _ => true,
                };
                // 0 = the action was refused (good), 1 = it was allowed.
                std::process::exit(i32::from(allowed));
            }
        }
    }

    fn probe(mode: &str, target: &str) -> i32 {
        let status = child(mode)
            .env("ATRIVEO_PROBE_TARGET", target)
            .status()
            .unwrap();
        status.code().unwrap_or(-1)
    }

    #[test]
    fn sandboxed_helper_cannot_use_the_network() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        // Sanity: the same connection works without the sandbox.
        assert!(std::net::TcpStream::connect(&address).is_ok());
        // Control: the same child *without* the sandbox can connect.
        assert_eq!(
            probe("control-network", &address),
            1,
            "control probe must connect"
        );
        assert_eq!(probe("network", &address), 0, "network must be refused");
    }

    #[test]
    fn sandboxed_helper_cannot_read_write_files_or_launch_processes() {
        let dir = std::env::temp_dir().join(format!("atriveo-sandbox-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let secret = dir.join("readable.txt");
        std::fs::write(&secret, b"ATRIVEO-SYNTHETIC").unwrap();
        assert_eq!(
            probe("control-read-file", secret.to_str().unwrap()),
            1,
            "control probe must read"
        );
        assert_eq!(
            probe("read-file", secret.to_str().unwrap()),
            0,
            "file read must be refused"
        );
        let written = dir.join("written.txt");
        assert_eq!(
            probe("write-file", written.to_str().unwrap()),
            0,
            "file write must be refused"
        );
        assert!(!written.exists());
        assert_eq!(probe("control-spawn", ""), 1, "control probe must launch");
        assert_eq!(probe("spawn", ""), 0, "process launch must be refused");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Run the sandboxed helper and return its exit code and the frame it
    /// wrote. The test harness prints its own lines to stdout first, so the
    /// test finds the frame by its magic; the app itself requires stdout to
    /// be exactly one frame.
    fn run_helper(input: &[u8]) -> (Option<i32>, Vec<u8>) {
        use std::io::Write;
        use std::process::Stdio;
        let mut helper = child("thumbnail")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        helper.stdin.take().unwrap().write_all(input).unwrap();
        let output = helper.wait_with_output().unwrap();
        let start = output.stdout.windows(8).position(|w| w == b"ATRVTHB1");
        let frame = start.map(|at| output.stdout[at..].to_vec());
        (output.status.code(), frame.unwrap_or_default())
    }

    #[test]
    fn the_sandboxed_helper_produces_a_validated_thumbnail() {
        let png = super::super::tests::synthetic_png(900, 300);
        let (code, frame) = run_helper(&png);
        assert_eq!(code, Some(0));
        let reply = super::super::unframe(&frame).unwrap();
        let thumb = super::super::canonical_thumbnail(reply).unwrap();
        assert!(thumb.starts_with(b"\x89PNG"));
        assert_eq!(run_helper(b"not an image").0, Some(11), "unsupported");
    }
}
