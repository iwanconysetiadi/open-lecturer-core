$ErrorActionPreference = "Stop"

# SDK packages are resolved from the local source tree in core/sdk.
& cargo @args
exit $LASTEXITCODE
