#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/12/22 12:33:41.959911
#+ Revised: 	2026/12/22 12:34:02.536933
# ------------------------------------------------------------------------------

# The checks the `checks` job of .github/workflows/ci.yml runs, in the same order, so one command before a
# push gives CI's answer on this machine: `bash packaging/ci.sh` from the repository root. The job calls this
# script too, so the commands live in one place. Setup that only CI needs (the Rust toolchain, the cargo-audit
# install) stays in the workflow. cargo-audit must be on PATH here: `cargo install cargo-audit --locked`.
# The rendered, real-input and installer tests are opt-in and are not run here (docs/development.md).
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked -p burnwarden-ui-tests --test rendered --test desktop_real --test installed -- -D warnings
cargo audit
python packaging/credits/render.py --check
cargo test --locked --workspace
