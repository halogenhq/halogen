# Appearance

Set the logo, colors, fonts and icons of a panel and the logo of its emails, choose light or dark, and size the sidebar and the content.

## Introduction

You may make a panel look like it belongs to your company without writing any CSS. For most teams, one color is enough to start with:

```go title="admin/panel.go"
Colors(halogen.NewColors().Primary("#3654d5"))
```

This page covers the name and logo, the logo of emails, colors, fonts, icons and the size of the layout. To change more than that, such as the corners of buttons, you may add [a CSS file of your own](../customization/themes.md#adding-a-css-file).

## Setting the name and logo

By default, the name of your application appears at the top of the sidebar and in the browser tab. It comes from `APP_NAME`. To use another name for the panel, use the `BrandName` method:

```go title="admin/panel.go"
BrandName("Shop")
```

If you have a logo, you may show it in place of the name using `BrandLogo`:

```go title="admin/panel.go"
BrandLogo("/logo.svg").
DarkModeBrandLogo("/logo-dark.svg").
BrandLogoHeight("1.75rem").
BrandLogoCollapsed("/logo-mark.svg")
```

Pass addresses of images that your application serves. Only the first line is required:

- `DarkModeBrandLogo` is a second image for dark mode.
- `BrandLogoHeight` sets the height as a CSS length, `1.5rem` by default.
- `BrandLogoCollapsed` is a small image for the collapsed sidebar, where a wide logo doesn't fit.

People who use a screen reader hear the panel's name in place of the logo, so set both.

## Setting the browser and home screen icons

The browser tab shows the first letters of the panel's name. You may set your own icon using `Favicon`. The `TouchIcon` is the one that a phone shows when someone adds the panel to their home screen. It should be a PNG image of 180 by 180 pixels:

```go title="admin/panel.go"
Favicon("/favicon.svg").
TouchIcon("/apple-touch-icon.png")
```

### Installing the panel as an app

You may let your team install the panel on their computer or phone, where it opens in a window of its own. Use the `Manifest` method for this. `ThemeColor` colors the browser's bar around it, and `Dark` sets another color for dark mode:

```go title="admin/panel.go"
Manifest().
ThemeColor(halogen.NewThemeColor("#fafaf9").Dark("#10110f"))
```

## Setting the logo of emails

The emails of a panel, such as a password reset or a sign-in code, use Laravel's layout. It shows `APP_NAME` at the top, even if the panel has another name.

To show your logo there, set `MAIL_LOGO_URL` to its public address:

```ini {title=".env"}
MAIL_LOGO_URL=https://shop.example.com/brand/logo-mail.png
```

Use a PNG image 64 pixels tall and at most 400 pixels wide, because Gmail and Outlook don't show SVG images. The other emails of your application show the logo too.

To change the words of these emails, see [Languages](languages.md#notifications).

## Changing the colors

A panel has six colors, and you may change them using the `Colors` method. Write each one as CSS does, such as a hex code or `oklch`:

```go title="admin/panel.go"
Colors(halogen.NewColors().Primary("#3654d5").Success("oklch(0.58 0.15 150)"))
```

- `Primary` is the color of main buttons, links and the selected item.
- `Success`, `Warning`, `Danger` and `Info` are for badges, messages and buttons that have a meaning.
- `Gray` is for neutral badges, switches and buttons. The page's background and text stay as they are.

Halogen makes lighter and darker shades of each color, for light and dark mode. It adjusts them until text is easy to read, so a button may be slightly darker than the color you wrote. If your theme changes the backgrounds, [check the contrast](../customization/design-tokens.md#checking-the-contrast) again.

The color can't be transparent.

### Adding a color

You may add a color of your own using `Register`. Give it a name in lowercase, with hyphens between words. The names of the six colors are taken:

```go title="admin/panel.go"
Colors(halogen.NewColors().Primary("#3654d5").Register("teal", "#0d9488"))
```

You may then name it with `schema.CustomColor` wherever Halogen takes a color, such as in a table column:

```go title="admin/products.go"
import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// teal is the color that the panel registers beside its own.
var teal = schema.CustomColor("teal")

// FeaturedTable shows a featured product's check in teal.
func FeaturedTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewIconColumn(&p.Featured).TrueColor(teal),
	)
}

```

If you use a color that the panel doesn't have, the application doesn't start.

## Changing the fonts

By default, the panel uses Inter for text, JetBrains Mono for code, and the serif font of the user's system. You may choose others using `Font`, `MonoFont` and `SerifFont`:

```go title="admin/panel.go"
Font(halogen.NewFont("Lexend").URL("/fonts/lexend.css")).
MonoFont(halogen.NewFont("IBM Plex Mono").URL("/fonts/ibm-plex-mono.css"))
```

`URL` is the address of a stylesheet that loads the font. Write this stylesheet in `public/`, with the font file beside it:

```css {title="public/fonts/lexend.css"}
@font-face {
    font-family: 'Lexend';
    src: url('lexend.woff2') format('woff2');
    font-weight: 100 900;
    font-display: swap;
}
```

`font-family` is the name that you give the panel. `100 900` is the range of weights in a variable font. If your font has one file for each weight, write one `@font-face` for each, with a single number.

Keep the font files in your application, because the panel's security policy refuses files from other sites. If you leave the address out, the font must already be on the user's computer.

## Changing the spacing

If your team works with long forms on small screens, you may bring everything closer together using the `Density` method:

```go title="admin/panel.go"
Density(schema.DensityCompact)
```

The rows of a table are already compact by default, so this changes what is around them. You may set [the density of a table](../tables/layout.md#styling-the-rows) on its own. On a touch screen, buttons stay large enough to press.

## Light and dark mode

By default, the panel follows the user's system, and users may choose another mode from their menu. The browser remembers the choice. To change the mode that the panel starts with, use `DefaultThemeMode`:

```go title="admin/panel.go"
DefaultThemeMode(schema.ThemeModeDark)
```

If your panel only looks right in one mode, set that mode, then take the choice out of the menu using `WithoutThemeSwitcher`. Every user then gets light mode here, whatever they chose before:

```go title="admin/panel.go"
DefaultThemeMode(schema.ThemeModeLight).
WithoutThemeSwitcher()
```

## Showing the environment

If your team uses a test version of the panel, it's easy to mistake it for the real one. You may show a badge and a colored line at the top using the `EnvironmentIndicator` method:

```go title="admin/panel.go"
EnvironmentIndicator()
```

The badge is amber on staging and blue on any other environment. In production it doesn't appear. On a phone the badge is in the sidebar, and the line stays at the top.

You may decide this yourself using `EnvironmentIndicatorFunc`. Here, the live store has a red badge, and local copies have none:

```go title="admin/panel.go"
EnvironmentIndicatorFunc(func(environment config.Environment) *halogen.EnvironmentIndicator {
	switch environment {
	case config.Local:
		return nil
	case config.Production:
		return halogen.NewEnvironmentIndicator("Live").Color(schema.ColorDanger)
	default:
		return halogen.EnvironmentIndicatorOf(environment)
	}
})
```

`NewEnvironmentIndicator` takes your own text, and `Color` sets its color. `EnvironmentIndicatorOf` gives the badge that Halogen would show, and a red one for production.

## Changing icons

Halogen includes the icons of [Lucide](https://lucide.dev/icons). You name one by its constant, so the `shopping-cart` icon is `schema.IconShoppingCart`.

The panel also shows icons of its own, such as the one in the search field. You may replace them using the `Icons` method:

```go title="admin/panel.go"
NavigationGroups(
	navigation.NewGroup("Sales").Icon(schema.IconShoppingCart),
	navigation.NewGroup("Catalog").Icon(schema.IconStore),
).
Icons(map[schema.IconAlias]schema.Icon{
	schema.IconAliasDashboardNavigationItem: schema.IconChartNoAxesColumn,
	schema.IconAliasTablesSearchField:       schema.IconTextSearch,
})
```

The [icon list](../shared/catalog-and-icons.md) names each place you may change.

### Using your own drawings

If you need an icon that Lucide doesn't have, such as your logo, you may add an icon set. It holds the drawings, and may also say where the panel uses them:

```go title="admin/panel.go"
import (
	_ "embed"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

//go:embed icons.json
var drawings []byte

// shopIcons is the shop's own icon set, which draws its mark from the
// server and gives it to the dashboard's item in the sidebar.
var shopIcons = halogen.NewIconSet("shop-icons", drawings).Icons(map[schema.IconAlias]schema.Icon{
	schema.IconAliasDashboardNavigationItem: schema.CustomIcon("shop-icons-mark"),
})

// Panel returns the shop's panel, with its mark beside its home.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		IconSet(shopIcons)
}

```

Each drawing is on a grid of 24 by 24. Its name starts with the ID of the set, so `shop-icons` has a drawing called `shop-icons-mark`. Write both in lowercase, with hyphens between words. The [icon list](../shared/catalog-and-icons.md) also names the SVG elements that a drawing may have.

You use the drawing anywhere with `schema.CustomIcon`.

You may add several sets with `IconSet`. If two of them replace the same icon, the last one wins. What you set with `Icons` wins over every set.

If only your own frontend components use a drawing, you may register it in the browser with `registerHalogenIcon` from `@halogenhq/core/registry`. It appears once your frontend code has loaded.

To use a set in several applications, put it in a module of its own:

```text
acme-halogen-phosphor-icons/
├── go.mod
├── icons.go
└── icons.json
```

`icons.go` holds a public function that returns the set, which `NewIconSet` makes as in the sample. An application passes what the function returns to `IconSet`.

If the set replaces all of the panel's icons, test it with `halogentest.AssertIconSetConforms`, which fails if a place has no icon.

## Changing the layout

### Limiting the width of pages

On a wide screen, long lines are hard to read, so pages stop at `80rem`. Dashboards and lists hold charts and tables instead of long lines, so they go on to `96rem`. You may set one width for all of them using `MaxContentWidth`. The login page and other small pages stop at `24rem`, which you change using `SimplePageMaxContentWidth`:

```go title="admin/panel.go"
MaxContentWidth(schema.Width6XL).
SimplePageMaxContentWidth(schema.WidthMD).
Sidebar(halogen.NewSidebar().Width("18rem").Breakpoint(schema.ScreenSizeMD))
```

A resource or a page may have a width of its own. If a table has many columns, you may let it use the whole window:

```go title="admin/orders.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders returns the shop's order resource.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		MaxContentWidth(schema.WidthFull).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Required().MaxLength(20).Unique(),
				form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).Required(),
				form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

```

### Resizing the sidebar

The sidebar is `16rem` wide, and `3rem` when collapsed. You may change this using the `Sidebar` method, with `Width` and `CollapsedWidth`:

```go title="admin/panel.go"
Sidebar(halogen.NewSidebar().Width("18rem").CollapsedWidth("4rem"))
```

### Choosing how the sidebar collapses

Users may collapse the sidebar with the button at the top, or with `Ctrl+B` (`Cmd+B` on a Mac). Only the icons remain, and the panel remembers this on their next visit.

On a window narrower than `80rem`, the sidebar starts as its icons, which leaves more room for the page. A user who opens it finds it open on the next visit too. It also collapses while the assistant or a discussion is open beside the page. It opens again when that closes. If a user opens the sidebar meanwhile, it stays open.

If you want to hide the whole sidebar instead of keeping its icons, use `FullyCollapsible`:

```go title="admin/panel.go"
Sidebar(halogen.NewSidebar().FullyCollapsible())
```

To keep it open at all times, use `WithoutCollapsing` instead.

### Opening the sidebar over the page

On a small screen there is no room beside the page, so the sidebar opens over it from a button. This happens below `64rem`, which includes a tablet held upright. Once the title has scrolled away, the top bar shows the page's name. You may choose another width using `Breakpoint`:

```go title="admin/panel.go"
Sidebar(halogen.NewSidebar().Breakpoint(schema.ScreenSizeMD))
```

## Available methods

These methods belong to the panel:

| Option | Method | Does |
|---|---|---|
| Name | `BrandName` | Replace the name of the application. |
| Logo | `BrandLogo`, `DarkModeBrandLogo`, `BrandLogoCollapsed` | Set the image, and others for dark mode and the collapsed sidebar. |
| Logo size | `BrandLogoHeight` | Set the height. |
| Browser icons | `Favicon`, `TouchIcon` | Set the icons of the tab and the home screen. |
| Installing | `Manifest`, `ThemeColor` | Let users install the panel, and color the browser's bar. |
| Colors | `Colors` | Set the palette. |
| Fonts | `Font`, `MonoFont`, `SerifFont` | Set the fonts of text, code and serif text. |
| Spacing | `Density` | Bring everything closer together. |
| Mode | `DefaultThemeMode`, `WithoutThemeSwitcher` | Choose the first mode, and take the choice out of the menu. |
| Environment | `EnvironmentIndicator`, `EnvironmentIndicatorFunc` | Mark environments other than production. |
| Icons | `Icons`, `IconSet` | Replace the panel's icons and add drawings. |
| Widths | `MaxContentWidth`, `SimplePageMaxContentWidth` | Limit pages and small pages. |
| Sidebar | `Sidebar` | Configure the sidebar. |

These belong to the values you pass:

| Option | Method | Does |
|---|---|---|
| Color roles | `Primary`, `Success`, `Warning`, `Danger`, `Info`, `Gray` | Change one of the six colors. |
| Your own color | `Register` | Add a color under a name. |
| Browser color | `NewThemeColor`, `Dark` | Set the color, and one for dark mode. |
| Font | `NewFont`, `URL` | Name a font and its stylesheet. |
| Environment badge | `NewEnvironmentIndicator`, `EnvironmentIndicatorOf`, `Color` | Set the text and color of the badge. |
| Sidebar width | `Width`, `CollapsedWidth` | Set the width when open and collapsed. |
| Sidebar collapsing | `FullyCollapsible`, `WithoutCollapsing` | Hide the whole sidebar, or keep it open. |
| Small screens | `Breakpoint` | Choose when the sidebar opens over the page. |
