# Changelog

## [0.2.3](https://github.com/iwanconysetiadi/open-lecturer-core/compare/v0.2.2...v0.2.3) (2026-12-12)


### Features

* **agent:** tighten skill loading prompts and first-message injection ([5ee8fce](https://github.com/iwanconysetiadi/open-lecturer-core/commit/5ee8fceb6dbe25ff34fd53c3633a6e9197e0f9fd))
* **assets:** add Groq, Nvidia, ZenMux and OpenCode logos ([946bcdb](https://github.com/iwanconysetiadi/open-lecturer-core/commit/946bcdb05364d31b434306b92ee70988c34cf2d2))
* **authoring:** add LaTeX engine detection and compile API ([1d59fb6](https://github.com/iwanconysetiadi/open-lecturer-core/commit/1d59fb68a16c1df6270f3d0849dff9018da20132))
* **cli:** add a deterministic citation check for agents ([12afe60](https://github.com/iwanconysetiadi/open-lecturer-core/commit/12afe606169a38d2293167f7d2dcddb2d7bbe687))
* **office:** allow OPEN_LECTURER_OFFICECLI_BIN to override the OfficeCLI path ([c31f03c](https://github.com/iwanconysetiadi/open-lecturer-core/commit/c31f03c550fd8443a705202dae3093f3de5a5596))
* **project:** add source snippets and multi-line citation parsing ([82530cb](https://github.com/iwanconysetiadi/open-lecturer-core/commit/82530cb3c2a9277a711e7da9a97459bd9cb47abb))
* **project:** scan citation integrity for a workspace ([2b600cc](https://github.com/iwanconysetiadi/open-lecturer-core/commit/2b600cc27d32985e88970235f30f1081a508ba85))
* **skills:** add Indonesian academic writing skill ([3dff89d](https://github.com/iwanconysetiadi/open-lecturer-core/commit/3dff89d8936f5ff8b6510938a6d6dbe4a4c2753d))
* **skills:** expand built-in academic skills and assistant rules ([3410aa2](https://github.com/iwanconysetiadi/open-lecturer-core/commit/3410aa2beb1f9fe0c31364c155648c71484cb01b))
* **team:** accept the others template category ([cfb2d0d](https://github.com/iwanconysetiadi/open-lecturer-core/commit/cfb2d0d33f6c4faacb28727eebf44c6f796de245))
* **team:** ask members to record durable user feedback in memory ([7164573](https://github.com/iwanconysetiadi/open-lecturer-core/commit/7164573f20c4d2bc4c32ab1dad5a227b33cc7175))
* **team:** clarify discovery and skill handoffs ([71a4b81](https://github.com/iwanconysetiadi/open-lecturer-core/commit/71a4b81c7669fb47a523b64edeaed764324d888e))
* **team:** integrate project knowledge and template support ([ffefd7f](https://github.com/iwanconysetiadi/open-lecturer-core/commit/ffefd7fc109e579b0a2a945ca205ff7f5ed25140))
* **team:** teach the leader blocked_by chains and trim its prompt ([60756ef](https://github.com/iwanconysetiadi/open-lecturer-core/commit/60756ef9ff8abc1fe2b18b754a77da6dafec55bc))
* **team:** use an optional embedding provider for team knowledge retrieval ([923de97](https://github.com/iwanconysetiadi/open-lecturer-core/commit/923de97cb3d3b3a6d005bbe1cf974e638a507bd2))
* **zotero:** create items through the local connector ([ab8a4fc](https://github.com/iwanconysetiadi/open-lecturer-core/commit/ab8a4fc22861282247fcda6d473fd225b66a6055))
* **zotero:** expose attachments and indexed full text ([834a8d7](https://github.com/iwanconysetiadi/open-lecturer-core/commit/834a8d73d5b62755da5527f6a7449e6ebc78b127))
* **zotero:** open Zotero PDF links from the shell and extend the service ([5a8f8be](https://github.com/iwanconysetiadi/open-lecturer-core/commit/5a8f8be7265e917b0089905f444ce01ade2f6443))
* **zotero:** persist the page cache across restarts ([ccdddfb](https://github.com/iwanconysetiadi/open-lecturer-core/commit/ccdddfb4ae1a6763a6c3aa0bd9027d4755391e68))
* **zotero:** return paged references with total ([bf99dac](https://github.com/iwanconysetiadi/open-lecturer-core/commit/bf99dacb2c89af0e7f6ee7e737242fb2f0ed3772))
* **zotero:** serve the last successful page when Zotero is offline ([9ea9651](https://github.com/iwanconysetiadi/open-lecturer-core/commit/9ea9651f074681d346255af2ddbe655cac5d20bd))


### Bug Fixes

* **providers:** send x-opencode-session for OpenCode gateways ([48b56d7](https://github.com/iwanconysetiadi/open-lecturer-core/commit/48b56d7dae286a1cf915e99d0b2dc9d58a8dcb47))
* **team:** expose artifact tools on the stdio MCP bridge ([cb83d73](https://github.com/iwanconysetiadi/open-lecturer-core/commit/cb83d735ad260b31c24cb145c608398e4a6b3301))


### Performance Improvements

* **team:** keep the discovery interview rules in one place ([e7cd02b](https://github.com/iwanconysetiadi/open-lecturer-core/commit/e7cd02beaa27d5a36231f85302b8f8c67944621e))


### Code Refactoring

* **auth:** rename the external user type to external ([e9eb041](https://github.com/iwanconysetiadi/open-lecturer-core/commit/e9eb04146724b3c1b9a96cb5625c5e0a5bb06977))
* **runtime:** drop the legacy aionrs alias and session directories ([a8bfe91](https://github.com/iwanconysetiadi/open-lecturer-core/commit/a8bfe91bec1b2508b76bbefd8685f9b5147b1948))


### Documentation

* **assistant:** add tool-use narration rules ([be6d693](https://github.com/iwanconysetiadi/open-lecturer-core/commit/be6d693c67e2ab67d033415984dd8330c99b94ab))
* **assistants:** add Indonesian writing and retrospective rules ([79180dc](https://github.com/iwanconysetiadi/open-lecturer-core/commit/79180dcdb6b649966637da3c3eef7cd177a3873e))
* **assistants:** add retrospective rules for the workspace lead ([b24333a](https://github.com/iwanconysetiadi/open-lecturer-core/commit/b24333a220299e399e5941d448fd2ecc4edb0d85))
* **assistants:** share academic production lessons ([96d10e2](https://github.com/iwanconysetiadi/open-lecturer-core/commit/96d10e28775cd61640ed7fdf018ad3c289dbaf8f))
* remove upstream product references from comments and fixtures ([b3c6efa](https://github.com/iwanconysetiadi/open-lecturer-core/commit/b3c6efa73c7e9d9973626c58da408fe304c29be8))
* **team:** mark team-prompts.md as a partly outdated reference ([ff1fd95](https://github.com/iwanconysetiadi/open-lecturer-core/commit/ff1fd9592af55e47ce4cd8e181b2b56e0d027b49))

## Open Lecturer Core changelog

## Unreleased

- Maintain the agent SDK as local source with `open-lecturer-sdk-*` package names and path dependencies.
- Use `open-lecturer` as the public runtime identifier while preserving stable database identities and reading legacy session stores.
- Provide twenty academic assistant presets with familiar four-letter names ending in `a`, English and Indonesian labels, and role-specific rules.
- Remove unrelated built-in assistant assets and obsolete upstream Git dependency update scripts.

The original core release history is preserved in [the upstream archive](../docs/upstream/core-changelog.md). Licensing and source attribution remain in [LICENSE](LICENSE) and [the SDK notice](sdk/NOTICE.md).
