# @halogenhq/react

The React renderer of [Halogen](https://github.com/halogenhq/halogen), the admin panel framework for Laravel for Rust. It draws the panel that the `halogen` crate describes: Inertia pages, forms, tables, actions and widgets, built on shadcn's ui-sdk base.

The `halogen-react` crate embeds this package's prebuilt bundle, so a panel needs no Node to run. Install the package only for frontend code of your own, which imports it:

```shell
npm install --save-dev @halogenhq/react
```

- **A theme.** `@halogenhq/react/app.css` is the renderer's whole stylesheet, which a theme imports first and then overrides. See [Panel configuration](https://github.com/halogenhq/halogen/blob/main/crates/halogen/docs/panel.md).
- **Components and pages of your own.** They take their props' types from `@halogenhq/core` and register through `@halogenhq/core/registry`. See [Plugins](https://github.com/halogenhq/halogen/blob/main/crates/halogen/docs/plugins.md).

Keep this package on the same version as the `halogen-react` crate. 0.x releases may change the public API between minor versions.

## License

MIT
