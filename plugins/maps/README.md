# Halogen Maps

Put a place on a map in your [Halogen](https://halogenhq.dev) panel: in a form, on a record's page, in a list and in a filter.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/maps/cover-dark.webp">
  <img src="https://raw.githubusercontent.com/halogenhq/plugins/main/listings/maps/cover-light.webp" alt="A venue's form: a map of Hanoi with a pin on the venue, above the Latitude and Longitude inputs that hold its place">
</picture>

> [!IMPORTANT]
> The maps come from [OpenStreetMap's tile server](https://operations.osmfoundation.org/policies/tiles/) unless you name another. It is free, run on donations, and has no guarantee. Its policy asks you to keep the credit on the map visible and to load no more tiles than people look at, and it may block an application at any time. For a commercial or a busy panel, use a tile server of your own or a paid one: `tiles` names it.
>
> The browser of whoever opens a map asks that server for the pictures. The server sees their IP address, the area on the map and your panel's domain, never the record or its page. The plugin sends nothing anywhere else.

- A map that fills two number inputs with a click. The inputs work without the map.
- The place on the record's page, with a link to a larger map.
- The coordinates in a list, and a place to filter by.
- The same map with a mouse, a finger or the keyboard.

## Install

| Laravel | Command | Setup |
|---|---|---|
| Rust | `cargo add halogen-maps` | [Guide](rust/README.md) |
| Go | `go get github.com/halogenhq/halogen-maps/go` | [Guide](go/README.md) |
| PHP | `composer require halogen/maps` | [Guide](php/README.md) |

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions), report a bug in [Issues](https://github.com/halogenhq/halogen/issues) or a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## Contributing

This plugin is developed in [`plugins/maps`](https://github.com/halogenhq/halogen/tree/main/plugins/maps) of [halogenhq/halogen](https://github.com/halogenhq/halogen). `halogenhq/halogen-maps` is its read-only copy. Open your pull request in halogenhq/halogen.

## License

[MIT](LICENSE). The maps are drawn by [Leaflet](https://leafletjs.com), whose BSD-2-Clause license each package carries in `dist/licenses.md`.
