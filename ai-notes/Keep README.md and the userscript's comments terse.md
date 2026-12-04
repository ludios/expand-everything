# Keep README.md and the userscript's comments terse

The user deletes text that a reader can do without:

- README.md: add only text that is essential, such as the terse line in "Supported sites" that AGENTS.md asks for. The user had an agent delete a sub-bullet under Substack that told how to add another publication's domain in Violentmonkey, even after it had been shortened. If something else seems worth documenting there, ask the user first.
- `expand.user.js`: the user's "Deslop" commit 1baf952c8397 deleted an 11-line rationale above the Substack block. Above a site block, besides the `// Test page:` and `// Expected:` lines, write only short notes (a line or so each) where a reader would otherwise break something, and put the reasons in the commit message.
