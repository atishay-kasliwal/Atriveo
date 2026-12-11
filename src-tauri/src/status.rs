use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: u16 = 1;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StatusRequest {
    pub protocol_version: u16,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusResponse {
    pub protocol_version: u16,
    pub app_version: &'static str,
    pub platform: &'static str,
    pub mode: &'static str,
    pub clipboard_access: bool,
    pub persistent_payloads: bool,
    pub external_processing: bool,
}

/// Every command checks the calling window and protocol version on each call.
pub fn authorize(window_label: &str, protocol_version: u16) -> Result<(), &'static str> {
    if window_label != "main" {
        return Err("window not authorized");
    }
    if protocol_version != PROTOCOL_VERSION {
        return Err("unsupported protocol version");
    }
    Ok(())
}

pub fn read_status(
    window_label: &str,
    request: StatusRequest,
) -> Result<StatusResponse, &'static str> {
    authorize(window_label, request.protocol_version)?;
    Ok(StatusResponse {
        protocol_version: 1,
        app_version: env!("CARGO_PKG_VERSION"),
        platform: std::env::consts::OS,
        mode: "foundation",
        clipboard_access: false,
        persistent_payloads: false,
        external_processing: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caller_and_protocol_are_checked_before_returning_status() {
        for label in ["", "main-child", "settings", "*"] {
            assert!(
                read_status(
                    label,
                    StatusRequest {
                        protocol_version: 1
                    }
                )
                .is_err()
            );
        }
        for version in [0, 2, u16::MAX] {
            assert!(
                read_status(
                    "main",
                    StatusRequest {
                        protocol_version: version
                    }
                )
                .is_err()
            );
        }
    }

    #[test]
    fn requests_cannot_smuggle_additional_privileged_operations() {
        for input in [
            r#"{"protocolVersion":1,"path":"/synthetic/example"}"#,
            r#"{"protocolVersion":1,"clipboardAccess":true}"#,
            r#"{"protocolVersion":"1"}"#,
            r#"{"protocolVersion":-1}"#,
            r#"{"protocolVersion":65536}"#,
            r#"{}"#,
        ] {
            assert!(serde_json::from_str::<StatusRequest>(input).is_err());
        }
    }

    #[test]
    fn foundation_status_exposes_no_privileged_capability_or_path() {
        let response = read_status(
            "main",
            StatusRequest {
                protocol_version: 1,
            },
        )
        .unwrap();
        let value = serde_json::to_value(response).unwrap();
        assert_eq!(value["clipboardAccess"], false);
        assert_eq!(value["persistentPayloads"], false);
        assert_eq!(value["externalProcessing"], false);
        assert_eq!(value["mode"], "foundation");
        assert_eq!(value.as_object().unwrap().len(), 7);
    }
}
