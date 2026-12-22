# halogen-forge-theme

The house style of The Forge, the magazine of [Halogen's reference application](../../README.md). Its newsroom and its contributors' portal both layer it:

```rust
Panel::new(AdminPolicy::view_panel)
    .renderer::<React>()
    .theme_preset::<halogen_forge_theme::Forge>()
```

`dist/theme.css` is the theme, with no build. It targets version 1 of the [theme contract](../../../../../docs/customization/themes.md#following-the-theme-contract), and sets a token and a rule:

- Corners of 0.375rem, close to the straight edges of the magazine's mark.
- Figures of one width in tables and stats, so that counts line up down a column.

The portal's blue belongs to that panel rather than the theme, since it tells the two panels apart.

The crate has the layout that `make:halogen-theme --crate` writes. It is `publish = false`, as Halogen's release publishes only the crates that it ships. The [Go Forge's theme](../../../../../go/examples/demo/themes/forge/theme.go) is the same stylesheet in a package of its application.

## Tests

```sh
cd rust
cargo test -p halogen-forge-theme
```

`assert_theme_conforms` checks the stylesheet against the theme contract and its colors against the contrast rules, in both modes and every density.
