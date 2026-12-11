# @halogenhq/react

The React renderer of [Halogen](https://github.com/halogenhq/halogen), the admin panel framework for Laravel for Rust and Laravel for Go. It draws the panel that a Halogen backend describes: Inertia pages, forms, tables, actions and widgets, built on shadcn's ui-sdk base.

The `halogen-react` crate and the Go module's `halogenhq.dev/halogen/react` package embed this package's prebuilt bundle, so a panel needs no Node to run. Install the package only for frontend code of your own, which imports it:

```shell
npm install --save-dev @halogenhq/react
```

- **A theme.** `@halogenhq/react/app.css` is the renderer's whole stylesheet, which a theme imports first and then overrides. See [Build and style a theme](https://halogenhq.dev/docs/0.x/shared/themes).
- **Components and pages of your own.** They take their props' types from `@halogenhq/core` and register through `@halogenhq/core/registry`. See [Draw custom fields, columns, entries and hook content](https://halogenhq.dev/docs/0.x/shared/custom-components).

Keep this package on the same version as the backend's Halogen release. 0.x releases may change the public API between minor versions.

## License

MIT
