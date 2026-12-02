#!/usr/bin/env bash
set -euo pipefail

# SDK packages are resolved from the local source tree in core/sdk.
exec cargo "$@"
