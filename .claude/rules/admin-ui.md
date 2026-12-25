---
paths:
  - "crates/typeset-admin/ui/**"
---

# The admin panel's interface

- The approved design is `docs/decisions/21-panel-design.md`; what it does not mention stays as it is.
- Texts are Turkish and English, in everyday words.
- After a change, renew the compiled bundle: `UPDATE_BUNDLE=1 cargo test -p typeset-admin --test bundle`.
- A change that can be seen is checked by looking at it: a screenshot at 390 px and one at desktop width, light and
  dark. Fix what looks worst, look once more, then stop.
- A new flow gets a browser test in `crates/typeset-cli/tests/admin.rs`; wait for an element, never for a fixed time.
