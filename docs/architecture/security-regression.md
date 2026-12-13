# Security regression suite

Status: in progress for #76. This page maps each threat in the [threat model](threat-model.md) (T01–T15) to the automated tests that cover it today. It also lists what is not covered yet and why. Every test uses synthetic data only; none reads the real clipboard or key store unless CI opts in.

CI runs everything listed here on **macOS 15** and **Windows Server 2025** (`cargo test`) and in Chromium (`npm test`). Tests marked *macOS* run only there. Tests marked *CI opt-in* need `ATRIVEO_KEYSTORE_TESTS=1` or `ATRIVEO_CLIPBOARD_TESTS=1`.

## Coverage by threat

| Threat | Tests | Not covered yet |
|---|---|---|
| **T01** Secret or excluded payload persists | `capture::coordinator`: `no_synthetic_marker_reaches_any_file_in_plain_text`, `privacy_rules_drop_content_before_storage`, `a_private_session_keeps_copies_in_memory_only_and_forgets_them`. `capture::policy`: `privacy_signals_win_before_anything_else`, `screens_recognisable_secrets`. Playwright: `apps can be excluded from capture` | Heuristics can't catch unmarked passwords (accepted residual risk). Live source-app attribution needs the hands-on runs in #78/#79 |
| **T02** Privacy-mode race resurrects an item | `a_purge_during_capture_prevents_storage`, `purge_removes_everything_and_blocks_writes_that_started_before_it` | OCR isn't built, so stale OCR can't happen yet (#44) |
| **T03** HTML, URL or script reaches the UI | Playwright: `hostile HTML, scripts and links in clipboard items stay inert text` (no element is created, no script runs, no dialog opens, no request is made; `javascript:` links get no link details; a right-to-left override is shown encoded), `code shows its language and link items show the site without fetching anything`, `sample actions remain usable offline without external requests`. `scripts/check-foundation-boundary.mjs` checks the CSP (`script-src 'self'`, `connect-src` IPC only, `object-src`/`frame-src 'none'`) and that the UI never uses `innerHTML` | Renderer engine bugs (accepted; kept small by CSP) |
| **T04** Decoder compromises the app | `decoder`: `rejects_bombs_before_allocating_and_other_hostile_input`, `svg_html_and_other_formats_are_never_decoded`, `helper_replies_must_be_exactly_one_frame`, `helper_pngs_are_fully_checked_and_re_encoded`, `a_forged_or_stalled_helper_is_rejected` (*macOS*). `decoder::sandbox` (*macOS*): network, file read/write and process launch are refused, each with an unsandboxed control | Windows has no restricted helper, so previews are off there (#66). No fuzzing harness yet |
| **T05** UI command reaches arbitrary files or history | `lib`: `forged_item_ids_and_selections_are_rejected`, `item_requests_cannot_carry_paths_or_extra_operations`, `settings_requests_reject_paths_and_unknown_fields`. `status`: caller and protocol checks, no request smuggling. `blobstore`: `rejects_ids_that_could_escape_the_blob_directory`. `history`: `search_matches_prefixes_and_never_interprets_query_syntax`, `rejects_invalid_items` | A compromised renderer can still see content it already displays (accepted) |
| **T06** Files leak plaintext | `no_synthetic_marker_reaches_any_file_in_plain_text` (database, WAL and attachment files), `no_plaintext_reaches_database_wal_or_journal_files`, `temp_storage_is_memory_only`, `ciphertext_hides_plaintext_and_is_randomized`, `export_copy_is_encrypted_and_opens_with_the_same_key`, `error_details_never_reach_the_export`, `data_directory_is_private_to_the_user` | Backups don't exist yet (#59) |
| **T07** Key unavailable, copied or reset | `wrong_or_missing_key_fails_closed_without_replacing_the_file`, `wrong_keys_fail_closed_and_destroy_removes_all_files`, `malformed_bundles_are_rejected`, `debug_output_never_shows_key_bytes`, `full_lifecycle_with_the_os_key_store` (*CI opt-in*) | No portable passphrase backup yet (#59) |
| **T08** Tampered blob accepted | `every_kind_of_tampering_is_rejected` (truncation, reorder, missing final chunk, wrong key/identity), `a_blob_moved_to_another_id_fails_authentication`, `a_tampered_page_is_detected_and_the_file_is_kept`, `damaged_file_is_reported_not_reset` | Backup manifests don't exist yet (#59) |
| **T09** Metadata fetch leaks privacy | Not applicable: Atriveo makes no network requests. Link items are parsed locally (Playwright tests above assert no requests) | Becomes relevant only if #63 is approved |
| **T10** Import escapes its destination | Not applicable: there is no import yet | Must be covered when #59 lands (absolute paths, `..`, symlinks, oversize and decompression bombs) |
| **T11** Copy loops or exhaustion | `atriveos_own_writes_are_not_captured_but_other_copies_are`, `copying_the_same_content_again_refreshes_instead_of_duplicating`, `unstable_snapshots_are_retried_then_dropped_never_mixed`, `empty_unsupported_and_oversized_snapshots_are_skipped`, `denied_access_stops_capture_without_retry_loops` | Performance budgets (#75) |
| **T12** Purge or retention destroys the wrong data | `retention_removes_oldest_unpinned_items_and_never_pinned_ones`, `retention_reports_over_quota_when_pinned_items_alone_exceed_it`, `collections_group_items_and_protect_them_from_retention`, `reconcile_removes_interrupted_and_unreferenced_files_only`, `delete_removes_item_search_entry_and_attachment_files` | Referenced files are never deleted; managed copies are not built (#47) |
| **T13** Update or build supply chain | CI: license and advisory checks (`check-licenses.mjs`, `check-storage-deps.mjs`, `npm audit`, `cargo audit`), SQLCipher source hash check, 14-day version policy | Signing and update verification arrive with releases (#34/#69/#85) |
| **T14** Paste targets the wrong window | Not applicable: Atriveo copies to the clipboard and never pastes into other apps | Relevant if direct paste is approved (#65/#66) |
| **T15** Rollback revives deleted content | `deletions_can_be_undone_until_the_window_passes` (undo ends after 10 minutes and finalized deletions stay gone), `text_edits_keep_the_original_and_detect_conflicts`, `refuses_a_database_from_a_newer_app_without_touching_it` | Restoring an old valid encrypted copy is unsolved without an external counter (accepted, documented in the threat model) |

## What changed in #76

- **Decoder output:** the app no longer passes the helper's PNG to the webview. It requires exactly one frame, decodes the PNG completely and encodes it again. A compromised helper can no longer smuggle extra bytes, metadata or a malformed PNG to the renderer ([restricted decoder](restricted-decoder.md)).
- **New tests:** a scan of every file on disk for seven synthetic markers sent down every capture path, a forged and a stalled helper, SVG/HTML/JPEG inputs, forged item IDs and request fields, and hostile HTML, `javascript:` and right-to-left-override links in the UI.

## Still open for #76

- Run the suite on real Mac and Windows machines with synthetic content and network observation (#78/#79).
- Add a fuzzing harness for the PNG path.
- Cover T10 import attacks when backup/import exists (#59).
