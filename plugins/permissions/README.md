# Halogen Permissions

Give roles to the users of your [Halogen](https://halogenhq.dev) panel and choose what each role may do, with [Spatie's laravel-permission](https://spatie.be/docs/laravel-permission).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/permissions/cover-dark.webp">
  <img src="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/permissions/cover-light.webp" alt="The Roles page: admin, author, contributor and editor, each with the 159 abilities it holds and its number of users">
</picture>

- A page to create roles and check what each one may do, grouped by resource.
- An action, a column and a filter to give roles to your users.
- A role never overrides your policies. It can only allow less.
- Nobody can give a role more than they may do themselves.
- Roles of their own for each tenant.

## Install

| Laravel | Command | Setup |
|---|---|---|
| PHP | `composer require halogen/permissions` | [Guide](php/README.md) |
| Rust | `cargo add halogen-permissions` | [Guide](rust/README.md) |
| Go | `go get github.com/halogenhq/halogen-permissions/go` | [Guide](go/README.md) |

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions), report a bug in [Issues](https://github.com/halogenhq/halogen/issues) or a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## Contributing

This plugin is developed in [`plugins/permissions`](https://github.com/halogenhq/halogen/tree/main/plugins/permissions) of [halogenhq/halogen](https://github.com/halogenhq/halogen). `halogenhq/halogen-permissions` is its read-only copy. Open your pull request in halogenhq/halogen.

## License

[MIT](LICENSE)
