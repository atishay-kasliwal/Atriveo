// Scratch feasibility spike for V1-06 (#141). Not part of Atriveo. Never writes a persistent item.
import Foundation
import LocalAuthentication
import Security

func osStatusName(_ s: OSStatus) -> String { "\(s) (\((SecCopyErrorMessageString(s, nil) as String?) ?? "?"))" }
let mode = CommandLine.arguments.dropFirst().first ?? "probe"

if mode == "probe" {
    // 1. Biometric availability, no prompt.
    let ctx = LAContext()
    var err: NSError?
    let bio = ctx.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: &err)
    let type: String = { switch ctx.biometryType { case .touchID: return "touchID"; case .faceID: return "faceID"; case .opticID: return "opticID"; case .none: return "none"; @unknown default: return "unknown" } }()
    print("biometrics_available=\(bio) biometry_type=\(type) error=\(err?.code ?? 0) \(err?.localizedDescription ?? "")")
    var err2: NSError?
    print("device_owner_auth_available=\(LAContext().canEvaluatePolicy(.deviceOwnerAuthentication, error: &err2))")
    print("domain_state_present=\(ctx.evaluatedPolicyDomainState != nil)")

    // 2. Biometric access control on a data-protection keychain item from an unsigned binary.
    var acErr: Unmanaged<CFError>?
    let ac = SecAccessControlCreateWithFlags(nil, kSecAttrAccessibleWhenUnlockedThisDeviceOnly, .biometryCurrentSet, &acErr)!
    let service = "dev.atriveo.spike141.throwaway"
    let q: [String: Any] = [kSecClass as String: kSecClassGenericPassword, kSecAttrService as String: service,
                            kSecAttrAccount as String: "synthetic", kSecUseDataProtectionKeychain as String: true,
                            kSecAttrAccessControl as String: ac, kSecValueData as String: Data("synthetic-test-value".utf8)]
    let add = SecItemAdd(q as CFDictionary, nil)
    print("dp_keychain_biometric_add=\(osStatusName(add))")
    if add == errSecSuccess { // clean up if it unexpectedly worked
        let d = SecItemDelete([kSecClass as String: kSecClassGenericPassword, kSecAttrService as String: service, kSecUseDataProtectionKeychain as String: true] as CFDictionary)
        print("cleanup_delete=\(osStatusName(d))")
    }

    // 3. Ephemeral Secure Enclave key (not stored) with biometric access control.
    var keyErr: Unmanaged<CFError>?
    let ac2 = SecAccessControlCreateWithFlags(nil, kSecAttrAccessibleWhenUnlockedThisDeviceOnly, [.privateKeyUsage, .biometryCurrentSet], nil)!
    let attrs: [String: Any] = [kSecAttrKeyType as String: kSecAttrKeyTypeECSECPrimeRandom, kSecAttrKeySizeInBits as String: 256,
                                kSecAttrTokenID as String: kSecAttrTokenIDSecureEnclave,
                                kSecPrivateKeyAttrs as String: [kSecAttrIsPermanent as String: false, kSecAttrAccessControl as String: ac2]]
    if let k = SecKeyCreateRandomKey(attrs as CFDictionary, &keyErr) {
        print("secure_enclave_ephemeral_key=created public_key_available=\(SecKeyCopyPublicKey(k) != nil)")
    } else {
        let e = keyErr!.takeRetainedValue() as Error as NSError
        print("secure_enclave_ephemeral_key=failed code=\(e.code) \(e.localizedDescription)")
    }
    var acErr3: Unmanaged<CFError>?
    _ = acErr; _ = acErr3
} else if mode == "prompt" {
    // 4. Interactive Touch ID prompt. No data is protected by it.
    let ctx = LAContext()
    ctx.localizedFallbackTitle = ""
    let sem = DispatchSemaphore(value: 0)
    let start = Date()
    ctx.evaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, localizedReason: "test Touch ID for an Atriveo feasibility spike. No data is unlocked") { ok, e in
        print("touch_id_prompt_result=\(ok) error=\((e as NSError?)?.code ?? 0) \(e?.localizedDescription ?? "") seconds=\(String(format: "%.1f", Date().timeIntervalSince(start)))")
        print("domain_state_after=\(ctx.evaluatedPolicyDomainState?.count ?? 0) bytes")
        sem.signal()
    }
    if sem.wait(timeout: .now() + 60) == .timedOut { print("touch_id_prompt_result=timeout") }
}
