# halogen-forge-theme

The house style of [The Forge](../../README.md), as a theme crate. The staff's panel and the writers' portal both use it:

```rust
Panel::new(AdminPolicy::view_panel)
    .renderer::<React>()
    .theme_preset::<halogen_forge_theme::Forge>()
```

It sets one rule: every figure in a table or a stat has the same width, so counts line up down a column. The colors, corners and spacing are Halogen's own. The portal's blue is set on that panel, since it tells the two panels apart.

`dist/theme.css` is the whole theme and needs no build. It targets version 3 of the [theme contract](../../../../../docs/customization/themes.md#following-the-theme-contract).

The file is a copy of [`examples/forge/theme/theme.css`](../../../../../examples/forge/theme/theme.css). Change it there, then run `node scripts/copies.mjs copy examples/forge/theme` at the repository's root to write every Forge's copy.

The crate has the layout that `make:halogen-theme --crate` writes. It isn't on crates.io.

## Tests

```sh
cd rust
cargo test -p halogen-forge-theme
```

`assert_theme_conforms` checks the stylesheet against the theme contract, and its colors against the contrast rules in both modes and every density.
