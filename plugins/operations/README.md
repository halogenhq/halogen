# Halogen Operations

See the queues, failed and finished jobs, batches and scheduled tasks of your application in your [Halogen](https://halogenhq.dev) panel, and start the tasks that you name from it.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/operations/cover-dark.webp">
  <img src="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/operations/cover-light.webp" alt="The Failed jobs page: an email's job that failed two days ago, with Retry, under the tabs Queues, Failed jobs, Finished jobs, Batches and Workflows">
</picture>

- The size of each queue, and how long its oldest job has waited.
- Failed jobs with their errors.
- Finished jobs, with how they ended and how long they took.
- Batches with their progress, to cancel.
- Workflow runs with their steps, in Rust and Go.
- Each scheduled task's runs, its next one, and whether it's healthy.
- Tasks that you name and your staff starts from the panel, with who started each run.
- Seeing the work and changing it are separate permissions.

## Install

| Laravel | Command | Setup |
|---|---|---|
| PHP | `composer require halogen/operations` | [Guide](php/README.md) |
| Rust | `cargo add halogen-operations` | [Guide](rust/README.md) |
| Go | `go get github.com/halogenhq/halogen-operations/go` | [Guide](go/README.md) |

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions), report a bug in [Issues](https://github.com/halogenhq/halogen/issues) or a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## Contributing

This plugin is developed in [`plugins/operations`](https://github.com/halogenhq/halogen/tree/main/plugins/operations) of [halogenhq/halogen](https://github.com/halogenhq/halogen). `halogenhq/halogen-operations` is its read-only copy. Open your pull request in halogenhq/halogen.

## License

[MIT](LICENSE)
