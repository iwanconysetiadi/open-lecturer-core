# Open Lecturer SDK

The agent SDK is maintained as local source in this repository. The desktop core uses path dependencies and does not fetch the engine from Git.

- `engine/`: agent orchestration, providers, tools, compaction, memory, MCP, and the optional standalone CLI.
- `support/`: protocol types, configuration, process management, and skills.
- `workspace-hack/`: the SDK's dependency feature helper.

All SDK packages use the `open-lecturer-sdk-` prefix. The optional CLI executable is `open-lecturer-agent`; the application backend is `open-lecturer-core`.

From the repository root:

```powershell
cargo build --manifest-path core/Cargo.toml -p open-lecturer-app
cargo build --manifest-path core/sdk/Cargo.toml -p open-lecturer-sdk-cli
```

The SDK is a separate Cargo workspace so its dependency versions and features remain explicit. Edit this source directly when adapting the engine. Preserve licensing and provenance described in [NOTICE.md](NOTICE.md).
