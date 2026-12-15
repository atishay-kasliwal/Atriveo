//! Choosing where a backup is saved or read from (#59).
//!
//! The core shows the native dialog itself and uses the result directly, so
//! the webview can neither supply nor learn a file path.

use crate::storage::backup::EXTENSION;
use std::path::PathBuf;
use std::sync::mpsc;
use tauri::{AppHandle, Manager};

#[derive(Clone, Copy)]
pub enum Purpose {
    Save,
    Open,
}

/// Show the dialog and wait for it, without blocking the main thread. `None`
/// means the user cancelled.
pub async fn choose(app: &AppHandle, purpose: Purpose, now_ms: i64) -> Option<PathBuf> {
    let (sender, receiver) = mpsc::channel();
    let handle = app.clone();
    // Both platforms need the dialog to be created on the main thread.
    app.run_on_main_thread(move || {
        let mut dialog = rfd::AsyncFileDialog::new().add_filter("Atriveo backup", &[EXTENSION]);
        if let Some(window) = handle.get_webview_window("main") {
            dialog = dialog.set_parent(&window);
        }
        match purpose {
            Purpose::Save => {
                let chosen = dialog
                    .set_title("Save backup")
                    .set_file_name(file_name(now_ms))
                    .save_file();
                wait(chosen, sender);
            }
            Purpose::Open => {
                let chosen = dialog.set_title("Choose a backup").pick_file();
                wait(chosen, sender);
            }
        }
    })
    .ok()?;
    tauri::async_runtime::spawn_blocking(move || receiver.recv().ok().flatten())
        .await
        .ok()
        .flatten()
}

fn wait(
    chosen: impl Future<Output = Option<rfd::FileHandle>> + Send + 'static,
    sender: mpsc::Sender<Option<PathBuf>>,
) {
    tauri::async_runtime::spawn(async move {
        let path = chosen.await.map(|file| file.path().to_path_buf());
        let _ = sender.send(path);
    });
}

/// `Atriveo backup 2026-12-14.atriveobackup`, dated in UTC.
fn file_name(now_ms: i64) -> String {
    let (year, month, day) = civil_date(now_ms.div_euclid(86_400_000));
    format!("Atriveo backup {year:04}-{month:02}-{day:02}.{EXTENSION}")
}

/// Days since 1970-01-01 to a Gregorian date (Howard Hinnant's
/// `civil_from_days`).
fn civil_date(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_carry_the_right_date() {
        for (days, date) in [
            (0, (1970, 1, 1)),
            (-1, (1969, 12, 31)),
            (11_016, (2000, 2, 29)),
            (20_801, (2026, 12, 14)),
            (47_540, (2100, 2, 28)),
            (47_541, (2100, 3, 1)),
        ] {
            assert_eq!(civil_date(days), date, "{days}");
        }
        assert_eq!(
            file_name(20_801 * 86_400_000 + 5),
            "Atriveo backup 2026-12-14.atriveobackup"
        );
    }
}
