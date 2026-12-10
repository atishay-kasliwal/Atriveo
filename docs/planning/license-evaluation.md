# Initial open source license evaluation

Status: options for owner review, no license selected or applied. Checked primary texts on 2026-12-10. Confirm dependency compatibility after stack evaluation and before accepting code.

| Candidate | Benefits | Tradeoffs for Atriveo |
|---|---|---|
| MIT | Short permissive grant; easy adoption and reuse | Requires copyright/permission notice preservation; permits proprietary downstream products; no express patent grant in its text |
| Apache-2.0 | Permissive use with explicit contributor patent grant and patent-litigation termination provisions | More notice/change-documentation obligations than MIT; does not require downstream modifications to remain open |
| GPL-3.0 | Copyleft distribution terms support continued source availability of covered derivatives | Distribution compliance and dependency combinations require more care; may limit integration with proprietary components; does not prevent charging for distributions |

A free upstream product and a license permitting commercial redistribution are compatible concepts. The product's free-core commitment is a governance promise; none of these options forces all downstream distributors to charge nothing. Do not claim a license alone guarantees privacy or security.

Decision questions: prioritize broad embedding versus reciprocal distribution? Is an express patent grant important? Which platform/crypto/OCR dependencies are compatible? How should extension boundaries and trademarks be governed? A recommendation should follow maintainer goals and dependency inventory rather than selecting on popularity.

Primary texts: [MIT](https://opensource.org/license/mit), [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0), [GPL-3.0](https://opensource.org/license/gpl-3-0). No custom license drafted.
