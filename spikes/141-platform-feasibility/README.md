# Scratch macOS spikes for V1-06 (#141): not for merge

Evidence for `docs/planning/credential-manager/platform-feasibility.md`. The branch is kept unmerged, as V1-06 requires. The spikes never write a persistent keychain item. Every write attempt is expected to fail for lack of an entitlement, and any unexpected success is deleted right away. No real data is used.

    swiftc -O spike.swift -o spike141 && ./spike141 probe   # no prompt
    ./spike141 prompt                                       # one Touch ID prompt, unlocks nothing
    swiftc -O persist.swift -o persist && ./persist          # persistent Secure Enclave key attempt
