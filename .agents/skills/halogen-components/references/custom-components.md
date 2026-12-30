# Host and plugin components

Rust paths start at `rust/halogen/src/`.

Use a panel field, column or entry with a related value first, as the Tags plugin and the Media library's column do. Write a custom element where none fits: plain, or in Lit bundled by the plugin's Vite build, as the Media library's field is. Nothing joins the import map for a plugin.

Declare the component on the server and register the drawing through an asset module. `make:halogen-component` writes the type, props schema, component and registration. Use `--element` for a custom element that works across renderers.

- In `custom/components.rs`, `CustomField`, `CustomColumn`, `CustomEntry`, `CustomFilter` and `CustomLayout` declare `COMPONENT` and `Props: Serialize + Send + Sync + 'static`. Keep the JSON Schema beside the component and type the props with the project's `types:halogen`.
- Use `CustomWidget` for serialized widget content, `HookComponent` for a layout hook and `CustomPage` with `PageHandler` for a page with server calls.
- Register a renderer component with `registerHalogenComponent`, a page with `registerHalogenPage` or a custom element with `registerHalogenElement`. List it in a panel asset module for boot checks. Handle load failure in its own place. A host takes UI SDK through the exports of its renderer's package, such as `@halogenhq/vue`, to share the panel's instance.
- Keep field validation and visibility on the server. For plugin-owned rows use `CustomField::related` and `RelatedValue<M>`. Read them with `TextColumn::related`, `CustomColumn::related`, `TextEntry::related` or `CustomEntry::related`. Go uses `form.RelatedValue[M, V]`.
- Pair a `RichEditorExtension` declaration with `registerHalogenEditorExtensions` for the TipTap extensions. Keep the allowed elements and marks consistent with the sanitizer.
