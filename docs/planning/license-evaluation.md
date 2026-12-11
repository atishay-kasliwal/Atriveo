# Open source license decision and evaluation

Status: owner accepted the recommended Apache-2.0 option on 2026-12-10; [decision record](https://github.com/atishay-kasliwal/Atriveo/issues/19#issuecomment-7610887487). The official [LICENSE](../../LICENSE) is added through the readiness PR. The comparison below records the alternatives considered. Resolve actual dependency/notices compatibility under #34.

| Candidate | Benefits | Tradeoffs for Atriveo |
|---|---|---|
| MIT | Short permissive grant; easy adoption and reuse | Requires copyright/permission notice preservation; permits proprietary downstream products; no express patent grant in its text |
| Apache-2.0 | Permissive use with explicit contributor patent grant and patent-litigation termination provisions | More notice/change-documentation obligations than MIT; does not require downstream modifications to remain open |
| GPL-3.0 | Copyleft distribution terms support continued source availability of covered derivatives | Distribution compliance and dependency combinations require more care; may limit integration with proprietary components; does not prevent charging for distributions |

A free upstream product and a license permitting commercial redistribution are compatible concepts. The product's free-core commitment is a governance promise; none of these options forces all downstream distributors to charge nothing. Do not claim a license alone guarantees privacy or security.

Decision questions: prioritize broad embedding versus reciprocal distribution? Is an express patent grant important? Which platform/crypto/OCR dependencies are compatible? How should extension boundaries and trademarks be governed? A recommendation should follow maintainer goals and dependency inventory rather than selecting on popularity.

Primary texts: [MIT](https://opensource.org/license/mit), [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0), [GPL-3.0](https://opensource.org/license/gpl-3-0). No custom license drafted.

Direct-source/build/license intake is recorded in [dependency-intake.md](../architecture/dependency-intake.md); it is not a full resolved transitive audit or legal clearance for every future package.
