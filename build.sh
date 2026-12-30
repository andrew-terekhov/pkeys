#!/bin/bash
# build.sh arm64|amd64|test|fmt: in Docker -> out/pkeys-<arch>
# PKEYS_JOB names a cache of its own, for a second copy of the source.
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p out/words
cp words/*.words out/words/
me=$(id -u):$(id -g)
run() { # image cargo-home commands
  docker run --rm -v "$PWD":/src -v "$PWD/out":/out -v pkeys-$what${PKEYS_JOB:+-$PKEYS_JOB}:/target -v pkeys-cargo:$2/registry -v pkeys-git:$2/git \
    -v pkeys-rustup-$what:/usr/local/rustup -v /usr/share/fonts:/usr/share/fonts:ro -e CARGO_TARGET_DIR=/target -w /src "$1" bash -euo pipefail -c "$3
chown -R $me /src/src /src/words /src/Cargo.lock /out"
}
what=$1
case $what in
amd64) run rust:1-slim /usr/local/cargo "cargo build --release && install -m755 /target/release/pkeys /out/pkeys-amd64" ;;
arm64) t=aarch64-unknown-linux-gnu
  # An image with Rust, this target and cargo-zigbuild.
  run "${PKEYS_CROSS:-gputube-cross}" /root/.cargo "cargo zigbuild --release --target $t.2.35 && install -m755 /target/$t/release/pkeys /out/pkeys-arm64" ;;
test) run rust:1-slim /usr/local/cargo "cargo test --workspace --config profile.test.opt-level=1" ;;
fmt) run rust:1-slim /usr/local/cargo "rustup component add rustfmt 2>/dev/null; cargo fmt --all" ;;
esac
