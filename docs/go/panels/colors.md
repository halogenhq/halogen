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

`halogen.Colors` sets the panel's palette: the six semantic roles and any color the panel registers beside them. A component picks one of them through `schema.Color`.

## Usage

::include[../../../go/examples/shop/docs/panels/colors/admin/panel.go#panels/colors/1]{meta='title="admin/panel.go"'}

**Binds to:** the panel's appearance, rather than a record column. A role you don't set keeps the theme's palette, whose primary is ink, `#181a15`, in light mode and chlorine, `#c9f31d`, in dark mode.

**Takes:** opaque CSS colors, including hex, named colors, RGB, HSL, OKLCH and display-P3 forms. **Checked at boot:** an invalid or translucent value fails the panel's boot check, and the application doesn't start:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel: "cobalt" isn't a brand color: give an opaque CSS color, such as #1447e6, royalblue, rgb(20 71 230) or oklch(0.505 0.2 268)
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Primary accent](#primary) | `Primary` | `string` | Brand actions and active states |
| [Success status](#success) | `Success` | `string` | Successful outcomes |
| [Warning status](#warning) | `Warning` | `string` | Conditions needing attention |
| [Information status](#info) | `Info` | `string` | Informational content |
| [Danger status](#danger) | `Danger` | `string` | Failures and destructive actions |
| [Neutral color](#gray) | `Gray` | `string` | Neutral badges and controls |
| [Registered colors](#register) | `Register` | a `string` name and a `string` color | A color beside the six, which components select with `schema.CustomColor` |

`halogen.NewColors` returns the palette with none of its roles replaced, and `Panel.Colors` gives it to the panel. Setting the same role or registered name twice keeps the last value. A [compiled theme stylesheet](../extending/themes.md#compile-a-custom-theme), which `Panel.Theme` loads in place of the renderer's, configures the surfaces beyond the palette.

## Semantic roles

### Primary accent [#primary]

The primary color marks the main action, links, selection, focus rings, active navigation and the first chart series:

::include[../../../go/examples/shop/docs/panels/colors/primary/panel.go#panels/colors/3]{meta='title="admin/panel.go"'}

[Primary API](https://pkg.go.dev/halogenhq.dev/halogen#Colors.Primary).

### Success status [#success]

Use `schema.ColorSuccess` for a successful outcome, such as a delivered order. [Success API](https://pkg.go.dev/halogenhq.dev/halogen#Colors.Success).

### Warning status [#warning]

Use `schema.ColorWarning` when the user needs to inspect a condition. Its foreground can be dark on a light amber fill. [Warning API](https://pkg.go.dev/halogenhq.dev/halogen#Colors.Warning).

### Information status [#info]

Use `schema.ColorInfo` for informational badges, callouts and notices. [Information API](https://pkg.go.dev/halogenhq.dev/halogen#Colors.Info).

### Danger status [#danger]

Use `schema.ColorDanger` for destructive controls and failures, and keep the operation's label explicit as well. [Danger API](https://pkg.go.dev/halogenhq.dev/halogen#Colors.Danger).

### Neutral color [#gray]

`schema.ColorGray` gives a neutral treatment. The theme keeps its body text and surfaces. [Gray API](https://pkg.go.dev/halogenhq.dev/halogen#Colors.Gray).

### Registered colors [#register]

Register a color when a domain category needs one of its own, such as a section of a store or a team. Give it a kebab-case name and a CSS color:

::include[../../../go/examples/shop/docs/panels/colors/register/panel.go#panels/colors/4]{meta='title="admin/panel.go"'}

A component selects it with `schema.CustomColor` wherever it takes a `schema.Color`: a column's or an entry's color, a badge's value colors, an action, a notification or a widget's content. Declare it once beside the builders that use it:

::include[../../../go/examples/shop/docs/panels/colors/register/products.go#panels/colors/5]{meta='title="admin/products.go"'}

The schema carries the color as `custom:teal`, and the renderer draws it from the shades that the panel derives for it.

`Register` refuses one of the six names, which their own methods set, and a name that isn't in kebab case, at boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel: the color primary is one of the panel's own: set it with its own setter, such as Primary
```

The panel doesn't boot when a resource, a relation manager, a page or a dashboard's filters selects a color that its colors don't register, or a color whose name isn't in kebab case:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource names the color amber, which the panel doesn't register: add it to the panel's colors, as NewColors().Register("amber", "#0d9488")
```

The boot check reads what the builders declare. A color that a function returns for each record, such as a column's `ColorFunc`, or that a notification or a widget's `Content` picks as a request runs, isn't known until that request, so the boot check doesn't see it. Use a semantic role when it already says what the color means; a registered color adds a meaning the six don't have. [Register API](https://pkg.go.dev/halogenhq.dev/halogen#Colors.Register).

## Derived shades

Each role and each registered color produces solid, foreground, hover, subtle and text tokens in both modes. A registered color's tokens are `--custom-{name}`, `--custom-{name}-foreground`, `--custom-{name}-hover`, `--custom-{name}-subtle` and `--custom-{name}-text`, so a name never replaces one of the theme's tokens.

The foreground on the solid and on its hover meets 4.5:1, and colored text meets 4.5:1 against the theme's surfaces and the subtle background. The primary color's focus ring and chart shade meet 3:1 against the surfaces. A registered color has no ring or chart shade of its own: a chart series in that color draws its solid shade.

Every shade keeps the color's hue in OKLCH. Each starts at its role's lightness and moves lighter or darker until its contrast holds. The solid and its hover keep the color's whole chroma in light mode and 85 % of it in dark mode, so a large fill doesn't glare on the dark surfaces: `#3654d5` stays `#3654d5` in light mode and becomes `#4c6cd9` in dark mode. The subtle background, the text, the ring and the chart shade each cap the chroma at their own limit, and a color outside sRGB loses chroma until it fits.

The shades are measured against the default theme's surfaces, so a theme stylesheet that changes the surfaces needs its own contrast verification. Color alone doesn't communicate status: pair it with text or an icon.

## Testing

Boot the panel in a test to catch invalid configuration, including a color that a resource selects and the panel doesn't register, and inspect both appearances in browser tests. `halogentest.AssertPanelBoots` runs the checks that the panel's `Register` runs and fails the test with every problem:

::include[../../../go/examples/shop/docs/panels/colors/tests/panel_test.go#panels/colors/8]{meta='title="tests/panel_test.go"'}

## See also

- How-to: [Brand a panel](branding.md)
- Reference: [Icons](icons.md)
- Reference: [Design tokens](../../shared/design-tokens.md)
- Explanation: [Accessibility responsibilities](../../shared/accessibility.md)
