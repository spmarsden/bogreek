#!/usr/bin/env sh

set -eu

# Ensure that the script is being run as root.
if [ "$(id -u)" -ne 0 ]; then
    echo "This script must be run as root." >&2
    exit 1
fi

# Get the location of the script.
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"

# Build the project.
"$SCRIPT_DIR/build.sh" release

# Install the built binary.
ln -s "$SCRIPT_DIR/target/release/bogreek" /usr/local/bin/
