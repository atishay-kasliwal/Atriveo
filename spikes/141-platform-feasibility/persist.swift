import Foundation
import Security
let ac = SecAccessControlCreateWithFlags(nil, kSecAttrAccessibleWhenUnlockedThisDeviceOnly, [.privateKeyUsage, .biometryCurrentSet], nil)!
let tag = "dev.atriveo.spike141.throwaway".data(using: .utf8)!
let attrs: [String: Any] = [kSecAttrKeyType as String: kSecAttrKeyTypeECSECPrimeRandom, kSecAttrKeySizeInBits as String: 256,
    kSecAttrTokenID as String: kSecAttrTokenIDSecureEnclave,
    kSecPrivateKeyAttrs as String: [kSecAttrIsPermanent as String: true, kSecAttrApplicationTag as String: tag, kSecAttrAccessControl as String: ac]]
var e: Unmanaged<CFError>?
if SecKeyCreateRandomKey(attrs as CFDictionary, &e) != nil {
    print("secure_enclave_persistent_key=created (unexpected); deleting")
    print("delete=", SecItemDelete([kSecClass as String: kSecClassKey, kSecAttrApplicationTag as String: tag] as CFDictionary))
} else { let n = e!.takeRetainedValue() as Error as NSError; print("secure_enclave_persistent_key=failed code=\(n.code) \(n.localizedDescription)") }
