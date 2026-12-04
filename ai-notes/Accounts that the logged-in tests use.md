# Accounts that the logged-in tests use

`with_login` finds each site's cookies in `~/.cache/cookies/SITE/` (see AGENTS.md). The user gave them on 2026-11-14 (the X cookies on 2026-11-20).

- IMDb and X: the user's own accounts. Keep page loads few.
- Criticker: Criticker remembers, for the account, the choice in a film's ratings filter ("All", "Reviews", ...). Leave it at "All", so that a probe or test doesn't change what the user sees.
- Patreon: since 2026-11-14, the account has been a free member of https://www.patreon.com/amandapalmer, because the user clicked "Join for free" in their own browser. In the tests' Chrome, a reCAPTCHA stops that click from completing, so don't try it there; ask before joining any other creator.
- Stack Exchange: `~/.cache/cookies/stackexchange/cookies.txt` has cookies only for `.stackexchange.com`, without `cf_clearance`. No test uses it.
