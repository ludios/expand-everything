# X's web app since November 2026

Since 2026-11-05, X has been replacing its web app with a rebuilt one ("x-web": React with server rendering, Relay, Tailwind classes, almost no `data-testid`). X moves logged-in accounts to it country by country, and both apps were still served on 2026-12-20 (the test account and logged-out visitors got the new one). So the block in `expand.user.js` keeps the previous design's selectors, which nothing here can test any more. Delete them once the previous app is gone.

## Reading X's script instead of loading pages

The new app's scripts are public and only minified, at the `https://abs.twimg.com/x-web/x-web/*.js` URLs that a saved page (`probe --html`) names in its `script` and `link rel="modulepreload"` tags. Download them with `curl` (no cookies) and search them for a button's English text in backticks, such as `` `Show` ``. The JSX around the text shows every variant of a component, including ones that no known page shows. The labels of the rows "Show replies" and "Show probable spam" are not in the scripts: the server sends them (`display_treatment.action_text` of a timeline cursor).

Found that way on 2026-12-20:

- A row that stands for hidden replies is a timeline cursor. `ShowMore` and `ShowMoreThreads` cursors are a `button[data-navigation-stop]` (the userscript clicks it). A `ShowMoreThreadsPrompt` cursor is a box with a label from the server and a small `button` whose text defaults to "Show": the previous design's "Show additional replies, including those that may contain offensive content". No page that shows one was found, so the userscript doesn't click it. A cursor that has a URL is an `a` instead of a `button`.
- "Show more" on a long post only expands the text in place (it sets `is_text_expanded` in the Relay store); it never navigates.
- The cover over sensitive media has three variants: the large one with the `icon-eye-off` icon, a text, and a "Show" `button` (the userscript clicks it); a compact one whose "Show" button has only an icon and `aria-label="Show"` (not clicked: no page with it was found); and one for an account that must verify its age, whose "Show" is an `a` to `/i/age_verification/start`, which the userscript must never click. The userscript's selector asks for a `button` for that reason.

## Studying a conversation

The conversation is a virtual list (`main li[data-index]`), which keeps only the rows near the viewport in the DOM, so one saved DOM misses most of it. `evaluate_main` awaits a promise, so one `probe` EXPRESSION can be an `(async () => {...})()` that scrolls down step by step, collects each row's `outerHTML` by its `data-index`, and returns them all: one page load gives the whole conversation. `probe` prints the clicks before it evaluates the expressions, so clicks that such scrolling causes are missing from `clicks:`.
