# Appearance

Set the logo, colors, fonts and icons of a panel and the logo of its emails, choose light or dark, and size the sidebar and the content.

## Introduction

You may make a panel look like it belongs to your company without writing any CSS. For most teams, one color is enough to start with:

```rs title="src/admin/mod.rs"
.colors(Colors::new().primary("#3654d5"))
```

This page covers the name and logo, the logo of emails, colors, fonts, icons and the size of the layout. To change more than that, such as the corners of buttons, you may add [a CSS file of your own](../customization/themes.md#adding-a-css-file).

## Setting the name and logo

By default, the name of your application appears at the top of the sidebar and in the browser tab. It comes from `APP_NAME`. To use another name for the panel, use the `brand_name` method:

```rs title="src/admin/mod.rs"
.brand_name("Shop")
```

If you have a logo, you may show it in place of the name using `brand_logo`:

```rs title="src/admin/mod.rs"
.brand_logo("/logo.svg")
.dark_mode_brand_logo("/logo-dark.svg")
.brand_logo_height("1.75rem")
.brand_logo_collapsed("/logo-mark.svg")
```

Pass addresses of images that your application serves. Only the first line is required:

- `dark_mode_brand_logo` is a second image for dark mode.
- `brand_logo_height` sets the height as a CSS length, `1.5rem` by default.
- `brand_logo_collapsed` is a small image for the collapsed sidebar, where a wide logo doesn't fit.

People who use a screen reader hear the panel's name in place of the logo, so set both.

## Setting the browser and home screen icons

The browser tab shows the first letters of the panel's name. You may set your own icon using `favicon`. The `touch_icon` is the one that a phone shows when someone adds the panel to their home screen. It should be a PNG image of 180 by 180 pixels:

```rs title="src/admin/mod.rs"
.favicon("/favicon.svg")
.touch_icon("/apple-touch-icon.png")
```

### Installing the panel as an app

You may let your team install the panel on their computer or phone, where it opens in a window of its own. Use the `manifest` method for this. `theme_color` colors the browser's bar around it, and `dark` sets another color for dark mode:

```rs title="src/admin/mod.rs"
.manifest()
.theme_color(ThemeColor::new("#fafaf9").dark("#10110f"))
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

A panel has six colors, and you may change them using the `colors` method. Write each one as CSS does, such as a hex code or `oklch`:

```rs title="src/admin/mod.rs"
.colors(
    Colors::new()
        .primary("#3654d5")
        .success("oklch(0.58 0.15 150)"),
)
```

- `primary` is the color of main buttons, links and the selected item.
- `success`, `warning`, `danger` and `info` are for badges, messages and buttons that have a meaning.
- `gray` is for neutral badges, switches and buttons. The page's background and text stay as they are.

Halogen makes lighter and darker shades of each color, for light and dark mode. It adjusts them until text is easy to read, so a button may be slightly darker than the color you wrote. If your theme changes the backgrounds, [check the contrast](../customization/design-tokens.md#checking-the-contrast) again.

The color can't be transparent.

### Adding a color

You may add a color of your own using `register`. Give it a name in lowercase, with hyphens between words. The names of the six colors are taken:

```rs title="src/admin/mod.rs"
.colors(Colors::new().primary("#3654d5").register("teal", "#0d9488"))
```

You may then name it with `Color::custom` wherever Halogen takes a color, such as in a table column:

```rs title="src/admin/resources/products.rs"
use halogen::Color;
use halogen::table::{IconColumn, Table};

use crate::models::Product;

const TEAL: Color = Color::custom("teal");

pub fn table(table: Table<Product>) -> Table<Product> {
    table.columns([IconColumn::new(Product::featured).true_color(TEAL)])
}
```

If you use a color that the panel doesn't have, the application doesn't start.

## Changing the fonts

By default, the panel uses Inter for text, JetBrains Mono for code, and the serif font of the user's system. You may choose others using `font`, `mono_font` and `serif_font`:

```rs title="src/admin/mod.rs"
.font(Font::new("Lexend").url("/fonts/lexend.css"))
.mono_font(Font::new("IBM Plex Mono").url("/fonts/ibm-plex-mono.css"))
```

`url` is the address of a stylesheet that loads the font. Write this stylesheet in `public/`, with the font file beside it:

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

If your team works with long forms on small screens, you may bring everything closer together using the `density` method:

```rs title="src/admin/mod.rs"
.density(Density::Compact)
```

The rows of a table are already compact by default, so this changes what is around them. You may set [the density of a table](../tables/layout.md#styling-the-rows) on its own. On a touch screen, buttons stay large enough to press.

## Light and dark mode

By default, the panel follows the user's system, and users may choose another mode from their menu. The browser remembers the choice. To change the mode that the panel starts with, use `default_theme_mode`:

```rs title="src/admin/mod.rs"
.default_theme_mode(ThemeMode::Dark)
```

If your panel only looks right in one mode, set that mode, then take the choice out of the menu using `without_theme_switcher`. Every user then gets light mode here, whatever they chose before:

```rs title="src/admin/mod.rs"
.default_theme_mode(ThemeMode::Light)
.without_theme_switcher()
```

## Showing the environment

If your team uses a test version of the panel, it's easy to mistake it for the real one. You may show a badge and a colored line at the top using the `environment_indicator` method:

```rs title="src/admin/mod.rs"
.environment_indicator()
```

The badge is amber on staging and blue on any other environment. In production it doesn't appear. On a phone the badge is in the sidebar, and the line stays at the top.

You may decide this yourself using `environment_indicator_with`. Here, the live store has a red badge, and local copies have none:

```rs title="src/admin/mod.rs"
.environment_indicator_with(|environment| match environment {
    Environment::Local => None,
    Environment::Production => {
        Some(EnvironmentIndicator::new("Live").color(Color::Danger))
    }
    _ => Some(EnvironmentIndicator::of(environment)),
})
```

`EnvironmentIndicator::new` takes your own text, and `color` sets its color. `EnvironmentIndicator::of` gives the badge that Halogen would show, and a red one for production.

## Changing icons

Halogen includes the icons of [Lucide](https://lucide.dev/icons). You name one by its constant, so the `shopping-cart` icon is `Icon::ShoppingCart`.

The panel also shows icons of its own, such as the one in the search field. You may replace them using the `icons` method:

```rs title="src/admin/mod.rs"
.navigation_groups([
    NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
    NavigationGroup::new(Department::Catalog).icon(Icon::Store),
])
.icons([
    (IconAlias::DashboardNavigationItem, Icon::ChartNoAxesColumn),
    (IconAlias::TablesSearchField, Icon::TextSearch),
])
```

The [icon list](../shared/catalog-and-icons.md) names each place you may change.

### Using your own drawings

If you need an icon that Lucide doesn't have, such as your logo, you may add an icon set. It holds the drawings, and may also say where the panel uses them:

```rs title="src/admin/mod.rs"
use halogen::{Icon, IconAlias, IconSet, Panel};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

const SHOP_MARK: Icon = Icon::custom("shop-icons-mark");

pub struct ShopIcons;

impl IconSet for ShopIcons {
    const ID: &'static str = "shop-icons";
    const DRAWINGS: &'static str = include_str!("icons.json");
    const ICONS: &'static [(IconAlias, Icon)] =
        &[(IconAlias::DashboardNavigationItem, SHOP_MARK)];
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .icon_set::<ShopIcons>()
}
```

Each drawing is on a grid of 24 by 24. Its name starts with the ID of the set, so `shop-icons` has a drawing called `shop-icons-mark`. Write both in lowercase, with hyphens between words. The [icon list](../shared/catalog-and-icons.md) also names the SVG elements that a drawing may have.

You use the drawing anywhere with `Icon::custom`.

You may add several sets with `icon_set`. If two of them replace the same icon, the last one wins. What you set with `icons` wins over every set.

If only your own frontend components use a drawing, you may register it in the browser with `registerHalogenIcon` from `@halogenhq/core/registry`. It appears once your frontend code has loaded.

To use a set in several applications, put it in a crate of its own:

```text
acme-halogen-phosphor-icons/
├── Cargo.toml
├── icons.json
└── src/
    └── lib.rs
```

`lib.rs` holds a public type that implements `IconSet`, as `ShopIcons` does, with `include_str!("../icons.json")` as its drawings. An application adds the type to its panel with `icon_set`.

If the set replaces all of the panel's icons, test it with `assert_icon_set_conforms`, which fails if a place has no icon.

## Changing the layout

### Limiting the width of pages

On a wide screen, long lines are hard to read, so pages stop at `80rem`. Dashboards and lists hold charts and tables instead of long lines, so they go on to `96rem`. You may set one width for all of them using `max_content_width`. The login page and other small pages stop at `24rem`, which you change using `simple_page_max_content_width`:

```rs title="src/admin/mod.rs"
.max_content_width(Width::SixExtraLarge)
.simple_page_max_content_width(Width::Medium)
.sidebar(Sidebar::new().width("18rem").breakpoint(ScreenSize::Md))
```

A resource or a page may have a width of its own. If a table has many columns, you may let it use the whole window:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Icon, Width};

use crate::admin::Department;
use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    navigation_icon = Icon::ShoppingCart,
    navigation_group = Department::Sales,
    max_content_width = Width::Full,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required()])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }
    // …
}
```

### Resizing the sidebar

The sidebar is `16rem` wide, and `3rem` when collapsed. You may change this using the `sidebar` method, with `width` and `collapsed_width`:

```rs title="src/admin/mod.rs"
.sidebar(Sidebar::new().width("18rem").collapsed_width("4rem"))
```

### Choosing how the sidebar collapses

Users may collapse the sidebar with the button at the top, or with `Ctrl+B` (`Cmd+B` on a Mac). Only the icons remain, and the panel remembers this on their next visit.

On a window narrower than `80rem`, the sidebar starts as its icons, which leaves more room for the page. A user who opens it finds it open on the next visit too. It also collapses while the assistant or a discussion is open beside the page. It opens again when that closes. If a user opens the sidebar meanwhile, it stays open.

If you want to hide the whole sidebar instead of keeping its icons, use `fully_collapsible`:

```rs title="src/admin/mod.rs"
.sidebar(Sidebar::new().fully_collapsible())
```

To keep it open at all times, use `without_collapsing` instead.

### Opening the sidebar over the page

On a small screen there is no room beside the page, so the sidebar opens over it from a button. This happens below `64rem`, which includes a tablet held upright. Once the title has scrolled away, the top bar shows the page's name. You may choose another width using `breakpoint`:

```rs title="src/admin/mod.rs"
.sidebar(Sidebar::new().breakpoint(ScreenSize::Md))
```

## Available methods

These methods belong to the panel:

| Option | Method | Does |
|---|---|---|
| Name | `brand_name` | Replace the name of the application. |
| Logo | `brand_logo`, `dark_mode_brand_logo`, `brand_logo_collapsed` | Set the image, and others for dark mode and the collapsed sidebar. |
| Logo size | `brand_logo_height` | Set the height. |
| Browser icons | `favicon`, `touch_icon` | Set the icons of the tab and the home screen. |
| Installing | `manifest`, `theme_color` | Let users install the panel, and color the browser's bar. |
| Colors | `colors` | Set the palette. |
| Fonts | `font`, `mono_font`, `serif_font` | Set the fonts of text, code and serif text. |
| Spacing | `density` | Bring everything closer together. |
| Mode | `default_theme_mode`, `without_theme_switcher` | Choose the first mode, and take the choice out of the menu. |
| Environment | `environment_indicator`, `environment_indicator_with` | Mark environments other than production. |
| Icons | `icons`, `icon_set` | Replace the panel's icons and add drawings. |
| Widths | `max_content_width`, `simple_page_max_content_width` | Limit pages and small pages. |
| Sidebar | `sidebar` | Configure the sidebar. |

These belong to the values you pass:

| Option | Method | Does |
|---|---|---|
| Color roles | `primary`, `success`, `warning`, `danger`, `info`, `gray` | Change one of the six colors. |
| Your own color | `register` | Add a color under a name. |
| Browser color | `ThemeColor::new`, `dark` | Set the color, and one for dark mode. |
| Font | `Font::new`, `url` | Name a font and its stylesheet. |
| Environment badge | `EnvironmentIndicator::new`, `EnvironmentIndicator::of`, `color` | Set the text and color of the badge. |
| Sidebar width | `width`, `collapsed_width` | Set the width when open and collapsed. |
| Sidebar collapsing | `fully_collapsible`, `without_collapsing` | Hide the whole sidebar, or keep it open. |
| Small screens | `breakpoint` | Choose when the sidebar opens over the page. |
