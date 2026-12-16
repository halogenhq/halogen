---
title: "Colors"
description: Look up the panel's semantic palette roles, registered colors, derived shades and contrast behavior.
type: reference
related:
  - panels/branding
  - extending/themes
  - panels/icons
  - forms/field-basics
prerequisites:
  - panels
filament: Colors
---

`Colors` defines the palette for a [panel](index.md). Use `Color` on a component to select a semantic role or a color you've registered.

## Usage

Pass a palette to `Panel::colors`. This `panel()` sets the primary accent in hex and the success color in OKLCH. Apply the palette to your panel alongside its renderer and resource registrations.

::include[../../../rust/examples/shop/docs/panels/src/colors.rs#panels/colors/1]{meta='title="src/admin/mod.rs"'}

Roles you leave out keep the theme's colors. The default primary is ink, `#181a15`, in light mode and chlorine, `#c9f31d`, in dark mode. Each value must be an opaque CSS color. You can use hex, named colors, RGB, HSL, OKLCH or display P3. Invalid and translucent colors panic during construction.

```text
`cobalt` isn't a brand color: give an opaque CSS color, such as `#1447e6`, `royalblue`, `rgb(20 71 230)` or `oklch(0.505 0.2 268)`
```

## Options

| Option | Method | Takes | Effect |
|---|---|---|---|
| [Primary accent](#primary) | `primary` | `&str` | Marks the main action and active items |
| [Success status](#success) | `success` | `&str` | Marks successful outcomes |
| [Warning status](#warning) | `warning` | `&str` | Draws attention to a condition |
| [Information status](#info) | `info` | `&str` | Highlights information |
| [Danger status](#danger) | `danger` | `&str` | Marks failures and destructive actions |
| [Neutral color](#gray) | `gray` | `&str` | Colors neutral controls and badges |
| [Registered colors](#register) | `register` | `&'static str`, `&str` | Associates a name with a color |

If you set a role or name twice, the last value wins. A [custom theme](../extending/themes.md) can supply its own palette and change the surfaces behind it.

## Semantic roles

Choose the role that describes the component. Users can then recognize the same outcome across a badge, a button and a notification.

### Primary accent [#primary]

For Shop's blue accent alone, chain this call on the panel builder.

::include[../../../rust/examples/shop/docs/panels/src/colors.rs#panels/colors/3]{meta='title="src/admin/mod.rs"'}

The accent also colors links, selections, focus rings, active navigation and the first chart series. [`Colors::primary`](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.primary)

### Success status [#success]

Mark a delivered order with `Color::Success`. [`Colors::success`](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.success)

### Warning status [#warning]

Use `Color::Warning` for low stock. A light amber fill can have dark foreground text to keep the label readable. [`Colors::warning`](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.warning)

### Information status [#info]

Choose `Color::Info` for a notice or an informational badge. [`Colors::info`](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.info)

### Danger status [#danger]

Pair `Color::Danger` with a label that names the destructive operation or explains the failure. [`Colors::danger`](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.danger)

### Neutral color [#gray]

Choose `Color::Gray` for a neutral badge. The theme still controls body text and page backgrounds. [`Colors::gray`](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.gray)

### Registered colors [#register]

Give featured products a distinct color without changing the meaning of success. In `panel()`, keep Shop's primary accent and register `teal` alongside it.

::include[../../../rust/examples/shop/docs/panels/src/colors.rs#panels/colors/4]{meta='title="src/admin/mod.rs"'}

In the products resource, import `halogen::Color` and declare `TEAL` once. The `table` function takes and returns a `Table<Product>`. Its icon column uses `TEAL` when `Product::featured` is true.

::include[../../../rust/examples/shop/docs/panels/src/colors.rs#panels/colors/5]{meta='title="src/admin/resources/products.rs"'}

`Color::custom` accepts kebab-case names. An invalid name fails constant evaluation in a constant and panics at runtime elsewhere. The schema carries `custom:teal`. You can use the same constant for entries, badges, actions and notifications.

Registering a semantic role by name panics.

```text
`primary` is one of the panel's own colors: replace it with `Colors::primary(..)`
```

If a resource, page or dashboard uses a color, either the panel or its theme must register it. Otherwise the panel fails to boot.

```text
ProductResource names the color `amber`, which the panel doesn't register: add it to the panel's colors, as `Colors::new().register("amber", "#0d9488")`
```

See [`Colors::register`](https://docs.rs/halogen/latest/halogen/struct.Colors.html#method.register) for the naming rules.

## Derived shades

Each color produces five tokens in each mode. For teal they are `--custom-teal`, `--custom-teal-foreground`, `--custom-teal-hover`, `--custom-teal-subtle` and `--custom-teal-text`.

Foreground text meets 4.5:1 contrast on the solid and hover fills. Colored text meets 4.5:1 on the default surfaces and the subtle fill. The primary focus ring and chart shade meet 3:1 on the surfaces. A chart uses a registered color's solid shade.

Halogen keeps the OKLCH hue and adjusts lightness for contrast. Solid and hover fills use the full chroma in light mode and 85% in dark mode. Shop's `#3654d5` becomes `#4c6cd9` in dark mode. Other shades limit chroma individually. Halogen reduces chroma further to fit sRGB when necessary.

## Testing

Run `halogen::testing::assert_panel_boots` against your application's panel to catch missing registrations. Shop's `panel_boots` test passes the result of `app::admin::panel()`.

::include[../../../rust/examples/shop/tests/panel_boots.rs#panels/colors/8]{meta='title="tests/panel_boots.rs"'}

Check light and dark mode in the browser, especially if a theme changes the surfaces used for contrast. Pair status colors with text or an icon.

## See also

- **How-to** [Brand a panel](branding.md)
- **Reference** [Design tokens](../../shared/design-tokens.md)
- **Explanation** [Accessibility responsibilities](../../shared/accessibility.md)
- **Testing** [Browser tests](../testing/browser-tests.md)
