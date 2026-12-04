# Cloudflare challenges in the tests' Chrome

Until commit 885ea7746afe (`geo_auto`, which makes Chrome report the timezone of its IP address), Cloudflare showed its "Just a moment..." challenge to the tests' Chrome on every Stack Exchange site, with or without the Stack Exchange cookies. After that commit (2026-11-14, on `xclank`), it let about 25 loads within an hour through, but it still challenged now and then when many loads happened close together, such as when reviewers ran the live tests in the same hour. The Stack Exchange tests put `document.title` in their error message: read it before concluding anything from a failure.

The user twice asked an agent to click the challenge's human check; the agent declined both times, because that check is Stack Exchange's own access control.
