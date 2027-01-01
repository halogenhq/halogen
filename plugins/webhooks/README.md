# Halogen Webhooks

Send webhooks from your [Halogen](https://halogenhq.dev) panel, and see the webhooks that your application receives.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/webhooks/cover-dark.webp">
  <img src="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/webhooks/cover-light.webp" alt="The Deliveries page: a delivery that was answered with 200 on its first try, and one that failed with 503 after five">
</picture>

- Addresses that staff add, each with a secret and the events that it receives.
- Your application's own events, which your code dispatches as it does today.
- Each delivery with its body, its tries and the start of every answer.
- **Send test** and **Send again**, for one delivery or a selection.
- A webhook goes off after it has failed for a day, and the sidebar says so.
- The calls that your application receives, to search and to process again.
- Built on Spatie's webhook server and webhook client.

## Install

| Laravel | Command | Setup |
|---|---|---|
| PHP | `composer require halogen/webhooks` | [Guide](php/README.md) |
| Rust | `cargo add halogen-webhooks` | [Guide](rust/README.md) |
| Go | `go get github.com/halogenhq/halogen-webhooks/go` | [Guide](go/README.md) |

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions), report a bug in [Issues](https://github.com/halogenhq/halogen/issues) or a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## Contributing

This plugin is developed in [`plugins/webhooks`](https://github.com/halogenhq/halogen/tree/main/plugins/webhooks) of [halogenhq/halogen](https://github.com/halogenhq/halogen). `halogenhq/halogen-webhooks` is its read-only copy. Open your pull request in halogenhq/halogen.

## License

[MIT](LICENSE)
