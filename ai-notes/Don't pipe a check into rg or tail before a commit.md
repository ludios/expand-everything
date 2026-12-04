# Don't pipe a check into rg or tail before a commit

The Bash tool's zsh doesn't set `pipefail`, so a pipeline's exit status is that of its last command. In a `&&` chain that ends in `git commit`, `cargo test | tail` hides a failed check, and `cargo clippy | rg PATTERN` fails a check that passed if `rg` doesn't find a line.
