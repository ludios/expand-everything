# Keep README.md and the userscript's comments terse

The user deletes text that a reader can do without:

- README.md: change it only as AGENTS.md requires (a terse line in "Supported sites"). The user deleted a sub-bullet under Substack that told how to add another publication's domain in Violentmonkey, even after it had been shortened. If something seems worth documenting there, ask first.
- `expand.user.js`: above a site block, write only the `// Test page:` and `// Expected:` lines and short notes on selectors. The user's "Deslop" commit 1baf952c8397 deleted an 11-line rationale above the Substack block. Put the reasons in the commit message; in the code, write at most a short line, and only where a reader would otherwise break something.
