#!/usr/bin/env bash
set -euo pipefail

npm run typecheck -w @signalforge/desktop
cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml
