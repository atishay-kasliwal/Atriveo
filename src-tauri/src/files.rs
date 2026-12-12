//! File references (#46). Atriveo stores copied files as references
//! (`file://` URIs) and never reads their contents. Availability is checked
//! only when the user opens an item, and never for network or removable
//! locations, so viewing history cannot trigger network or disk-spin-up
//! activity on remote shares.

use serde::Serialize;
use std::path::{Path, PathBuf};

const MAX_FILES: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Availability {
    Available,
    Missing,
    /// Network, removable or otherwise unchecked location.
    NotChecked,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileReference {
    pub name: String,
    pub folder: String,
    pub availability: Availability,
}

fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = text.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Parse a `text/uri-list` into local paths (only `file://` URIs).
pub fn parse_uri_list(list: &str) -> Vec<PathBuf> {
    list.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| line.strip_prefix("file://"))
        .filter_map(|rest| {
            // file:///path or file://localhost/path
            let rest = rest.strip_prefix("localhost").unwrap_or(rest);
            let decoded = percent_decode(rest)?;
            if cfg!(windows) {
                // file:///C:/Users/x -> C:/Users/x
                Some(PathBuf::from(decoded.trim_start_matches('/')))
            } else {
                Some(PathBuf::from(decoded))
            }
        })
        .take(MAX_FILES)
        .collect()
}

/// Locations that may be network or removable storage.
fn is_unchecked_location(path: &Path) -> bool {
    let text = path.to_string_lossy();
    if cfg!(target_os = "macos") {
        text.starts_with("/Volumes/") || text.starts_with("/Network/")
    } else if cfg!(windows) {
        // UNC shares (\\server\share) and anything not on the system drive.
        text.starts_with("\\\\") || text.starts_with("//") || {
            let system = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
            !text
                .to_ascii_uppercase()
                .starts_with(&system.to_ascii_uppercase())
        }
    } else {
        text.starts_with("/mnt/") || text.starts_with("/media/") || text.starts_with("/run/media/")
    }
}

pub fn describe(list: &str) -> Vec<FileReference> {
    parse_uri_list(list)
        .into_iter()
        .map(|path| {
            let availability = if !path.is_absolute() || is_unchecked_location(&path) {
                Availability::NotChecked
            } else if path.symlink_metadata().is_ok() {
                Availability::Available
            } else {
                Availability::Missing
            };
            FileReference {
                name: path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.to_string_lossy().into_owned()),
                folder: path
                    .parent()
                    .map(|parent| parent.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                availability,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_file_uris_and_ignores_other_schemes_and_comments() {
        let list = "# comment\r\nfile:///tmp/Report%20Final.pdf\r\nhttps://example.org/x\r\nfile://localhost/tmp/a%23b.txt\r\n";
        let paths = parse_uri_list(list);
        assert_eq!(paths.len(), 2);
        assert!(paths[0].to_string_lossy().ends_with("Report Final.pdf"));
        assert!(paths[1].to_string_lossy().ends_with("a#b.txt"));
        assert!(parse_uri_list("file:///bad%zz").is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn reports_available_missing_and_unchecked_files_without_reading_them() {
        let dir = std::env::temp_dir().join(format!("atriveo-files-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let present = dir.join("present.txt");
        std::fs::write(&present, b"synthetic").unwrap();
        let missing = dir.join("moved away.txt");
        let list = format!(
            "file://{}\r\nfile://{}\r\nfile:///Volumes/SyntheticShare/report.pdf\r\n",
            present.display(),
            missing.display().to_string().replace(' ', "%20"),
        );
        let files = describe(&list);
        assert_eq!(files[0].availability, Availability::Available);
        assert_eq!(files[0].name, "present.txt");
        assert_eq!(files[1].availability, Availability::Missing);
        assert_eq!(files[1].name, "moved away.txt");
        if cfg!(target_os = "macos") {
            assert_eq!(files[2].availability, Availability::NotChecked);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
