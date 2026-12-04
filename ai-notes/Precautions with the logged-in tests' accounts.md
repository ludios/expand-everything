# Precautions with the logged-in tests' accounts

- IMDb and X (whose cookies directory is `twitter`): accounts in real use, not made for the tests. Keep page loads few.
- Criticker remembers, for the account, the choice in a film's ratings filter. Don't change it; it was "All" on 2026-11-14.
- Patreon: the account is a free member of the creator of `MEMBER_POSTS_PAGE` (in `e2e/tests/sites/patreon.rs`). In the tests' Chrome, a reCAPTCHA stopped "Join for free" from completing, so the membership was made in another browser. Ask the user before joining any other creator.
