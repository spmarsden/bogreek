#!/usr/bin/env sh
set -eu

usage() {
    printf 'Usage: %s [debug|release]\n' "$0" >&2
}

if [ "$#" -gt 1 ]; then
    usage
    exit 2
fi

profile=${1:-release}
case "$profile" in
    debug)
        cargo build --manifest-path "$(dirname "$0")/Cargo.toml"
        ;;
    release)
        cargo build --release --manifest-path "$(dirname "$0")/Cargo.toml"
        ;;
    *)
        printf 'Unknown build profile: %s\n' "$profile" >&2
        usage
        exit 2
        ;;
esac
