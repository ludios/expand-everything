# React's props on an element come before it handles the element's events

React sets `__reactProps$...` on an element (which `react_hydrated` in `expand.user.js` checks) while it hydrates the element, before it commits the hydration. Until the commit, React drops some events of the element, such as `toggle`. On a busy machine (load average 100), that window lasted long enough for the userscript to open every `<details>` on code.claude.com's changelog in it, leaving each saying "Show". The block there now repeats the `toggle` event until the page shows that React handled it.
