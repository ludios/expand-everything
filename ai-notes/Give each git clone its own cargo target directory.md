# Give each git clone its own cargo target directory

In a `git clone --shared` copy of this repository, don't point `CARGO_TARGET_DIR` at the main repository's `e2e/target` (or at another copy's) to save a build. Cargo treats the e2e crate as fresh across checkouts that share a target directory, and the crate has the path of its own checkout's `expand.user.js` compiled in (`env!("CARGO_MANIFEST_DIR")` in `e2e/src/userscript.rs`). So a test can silently run another checkout's userscript, or fail because that checkout has been deleted. A first build in a new target directory takes about 30 seconds.

Also, in a `&&` chain before a commit, don't pipe a check's output into `rg` or `tail`: the pipeline's exit status is that of its last command, which hides the check's failure.
