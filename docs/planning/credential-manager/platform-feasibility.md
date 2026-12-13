# Platform feasibility: biometrics, keychain access control and passkeys

Status: **planning research for V1-06 ([#141](https://github.com/atishay-kasliwal/Atriveo/issues/141)), partial.** The macOS biometric and keychain results below were measured on 2026-12-12. The Windows, passkey and native messaging sections still need evidence. Spike code is on branch [`test/141-platform-spikes`](https://github.com/atishay-kasliwal/Atriveo/tree/test/141-platform-spikes/spikes/141-platform-feasibility) at `9db1d40`, kept unmerged as the issue requires. The spikes never stored a keychain item.

## macOS: measured

Test machine: MacBook Air (Apple M3), macOS 27.2.1 (build 26B131), Swift 6.4.2. The spike binary was ad-hoc signed, with no team identifier and no entitlements, which is how an unsigned development build of Atriveo behaves.

| Check | Result | What it means |
|---|---|---|
| `LAContext.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics)` | Available, biometry type Touch ID | Availability can be detected without a prompt |
| `evaluatedPolicyDomainState` | Present (32 bytes) | Atriveo can detect fingerprint enrollment changes and then require the master password, as V2-03 (#146) specifies |
| Touch ID prompt through LocalAuthentication | Succeeded (owner touched the sensor, 3.8 s) | Prompts work in unsigned builds, but a prompt alone is **not** a cryptographic binding. Another process running as the same user could skip it |
| Data-protection keychain item with `biometryCurrentSet` access control | **Refused: `-34018`, a required entitlement is not present.** Nothing was written | Biometric-protected key storage needs a signed build with keychain entitlements |
| Ephemeral Secure Enclave key (`kSecAttrIsPermanent = false`) with biometric access control | Created | Secure Enclave is usable, but an ephemeral key disappears when the app quits |
| Persistent Secure Enclave key | **Refused: `-34018`** | Persistent hardware-bound keys also need the entitlement |

### Consequences for the design

1. **Biometric unlock is a signed-build feature.** The device key in V2-03 must live in the data-protection keychain with `biometryCurrentSet` access control (or behind a Secure Enclave key), which needs a code signature with keychain entitlements and a provisioning profile. This adds a requirement to the signing work in #64 and #80. Only an Apple Development certificate is available on this machine; there is no Developer ID.
2. **Do not gate the vault key with a LocalAuthentication prompt alone.** It would look like biometric protection but give none against a same-user process. Releases must bind the key to the keychain access control.
3. **Development builds fall back to the master password.** Unsigned builds show biometric unlock as unavailable, with a clear explanation, instead of using a weaker mechanism.
4. **Enrollment changes are detectable.** Compare the stored domain state on unlock, and invalidate the device key when it changes. `biometryCurrentSet` also invalidates the item automatically.

## Windows: still needed

| Item | Plan | Needs |
|---|---|---|
| Windows Hello availability and prompt (`UserConsentVerifier`) | Spike on real hardware | A Windows machine with Hello (fingerprint, face or PIN). CI runners have no Hello hardware |
| Hello-gated key (`KeyCredentialManager`) versus prompt plus DPAPI | Compare binding strength, as on macOS | Same hardware |
| DPAPI current-user protection | Already shown in ADR 0004 CI tests | Done |
| Behavior without Hello hardware | Spike on the CI runner | CI |

## Passkeys and browser messaging: still needed

- **macOS credential provider and the Windows plugin authenticator** need extension packaging and entitlements that this spike did not test. Track the minimum OS versions and packaging requirements here once tested.
- **Native messaging host registration** for Chrome, Edge and Firefox can be checked on the macOS and Windows CI runners with an echo host and a test extension. Safari needs a signed containing app. This overlaps with V4-01 (#171).

## Status of the acceptance criteria

- [x] macOS feasibility table with tested versions, hardware and results.
- [x] Signing and entitlement requirements linked to #64.
- [ ] Windows feasibility table (needs Hello hardware).
- [ ] Passkey provider and native messaging evidence on both OSes.
- [ ] Minimum supported OS versions recommended (input to D04).
