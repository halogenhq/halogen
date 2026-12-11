# @halogenhq/conformance

Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.

This package checks that a renderer draws Halogen's schema and hosts custom elements according to the shared contract. It provides the schema corpus, element fixtures and test suites without depending on a UI framework.

Renderer authors use `runCorpus` and `runElements`; plugin authors use `runPluginElements` from `@halogenhq/conformance/plugin`. The suites check behavior and accessibility. Keep this package on the same Halogen release as `@halogenhq/core`.

Read the [frontend conformance guide](https://halogenhq.dev/docs/main/shared/frontend-conformance) for setup and the [element contract](https://halogenhq.dev/docs/main/shared/element-contract) for what custom elements receive and send.

License: MIT.
