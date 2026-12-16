# Traps that let a test pass without what it tests

The userscript's `MutationObserver` watches only `childList` (with `subtree`), so a change of only attributes or text, such as a `<details>` that the user closes, doesn't make the userscript look at the page again. A test that something the user collapsed stays collapsed passes even against a userscript that would expand it again, unless the test also adds an element to the page (as `change_page` in `e2e/tests/sites/criticker.rs` does) or otherwise makes the userscript look. Check such a test against a userscript that does expand it again.

Similarly, a test of following a link in a single-page app must wait until the app handles the link's clicks (for React, until the link has `__reactProps$...`): a click before that loads a new page, which a userscript that runs only on the link's target also passes.
