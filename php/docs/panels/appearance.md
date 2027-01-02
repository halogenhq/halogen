# Appearance

Set the logo, colors, fonts and icons of a panel and the logo of its emails, choose light or dark, and size the sidebar and the content.

## Introduction

You may make a panel look like it belongs to your company without writing any CSS. For most teams, one color is enough to start with:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Colors;

->colors(Colors::make()->primary('#3654d5'));
```

This page covers the name and logo, the logo of emails, colors, fonts, icons and the size of the layout. To change more than that, such as the corners of buttons, you may add [a CSS file of your own](../customization/themes.md#adding-a-css-file).

## Setting the name and logo

By default, the name of your application appears at the top of the sidebar and in the browser tab. It comes from `APP_NAME`. To use another name for the panel, use the `brandName` method:

```php title="app/Providers/AdminPanelProvider.php"
->brandName('Shop');
```

If you have a logo, you may show it in place of the name using `brandLogo`:

```php title="app/Providers/AdminPanelProvider.php"
->brandLogo('/logo.svg')
->darkModeBrandLogo('/logo-dark.svg')
->brandLogoHeight('1.75rem')
->brandLogoCollapsed('/logo-mark.svg');
```

Pass addresses of images that your application serves. Only the first line is required:

- `darkModeBrandLogo` is a second image for dark mode.
- `brandLogoHeight` sets the height as a CSS length, `1.5rem` by default.
- `brandLogoCollapsed` is a small image for the collapsed sidebar, where a wide logo doesn't fit.

People who use a screen reader hear the panel's name in place of the logo, so set both.

## Setting the browser and home screen icons

The browser tab shows the first letters of the panel's name. You may set your own icon using `favicon`. The `touchIcon` is the one that a phone shows when someone adds the panel to their home screen. It should be a PNG image of 180 by 180 pixels:

```php title="app/Providers/AdminPanelProvider.php"
->favicon('/favicon.svg')
->touchIcon('/apple-touch-icon.png');
```

### Installing the panel as an app

You may let your team install the panel on their computer or phone, where it opens in a window of its own. Use the `manifest` method for this. `themeColor` colors the browser's bar around it, and `dark` sets another color for dark mode:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\ThemeColor;

->manifest()
->themeColor(ThemeColor::make('#fafaf9')->dark('#10110f'));
```

## Setting the logo of emails

The emails of a panel, such as a password reset or a sign-in code, use Laravel's layout. It shows `APP_NAME` at the top, even if the panel has another name.

To show your logo there, copy Laravel's email views to your application:

```shell
php artisan vendor:publish --tag=laravel-mail
```

Then replace the content of the link in the header with your logo:

```html {title="resources/views/vendor/mail/html/header.blade.php"}
<a href="{{ $url }}" style="display: inline-block;">
    <img src="https://shop.example.com/brand/logo-mail.png" height="32" alt="Shop">
</a>
```

Use a PNG image, because Gmail and Outlook don't show SVG images. The other emails of your application show the logo too.

To change the words of these emails, see [Languages](languages.md#notifications).

## Changing the colors

A panel has six colors, and you may change them using the `colors` method. Write each one as CSS does, such as a hex code or `oklch`:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Colors;

->colors(
    Colors::make()
        ->primary('#3654d5')
        ->success('oklch(0.58 0.15 150)'),
);
```

- `primary` is the color of main buttons, links and the selected item.
- `success`, `warning`, `danger` and `info` are for badges, messages and buttons that have a meaning.
- `gray` is for neutral badges, switches and buttons. The page's background and text stay as they are.

Halogen makes lighter and darker shades of each color, for light and dark mode. It adjusts them until text is easy to read, so a button may be slightly darker than the color you wrote. If your theme changes the backgrounds, [check the contrast](../customization/design-tokens.md#checking-the-contrast) again.

The color can't be transparent.

### Adding a color

You may add a color of your own using `register`. Give it a name in lowercase, with hyphens between words. The names of the six colors are taken:

```php title="app/Providers/AdminPanelProvider.php"
->colors(Colors::make()->primary('#3654d5')->register('teal', '#0d9488'));
```

You may then name it with `CustomColor` wherever Halogen takes a color, such as in a table column:

```php title="app/Admin/ProductResource.php"
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Schema\CustomColor;
use Halogen\Table\IconColumn;
use Halogen\Table\Table;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function form(Columns $product): Form
    {
        return Form::make([Toggle::make($product->featured)]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            IconColumn::make($product->featured)->trueColor(new CustomColor('teal')),
        ]);
    }
}
```

While `APP_DEBUG` is on, the panel shows an error if a table, a form, an infolist or an action uses a color that it doesn't have.

## Changing the fonts

By default, the panel uses Inter for text, JetBrains Mono for code, and the serif font of the user's system. You may choose others using `font`, `monoFont` and `serifFont`:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Font;

->font(Font::make('Lexend')->url('/fonts/lexend.css'))
->monoFont(Font::make('IBM Plex Mono')->url('/fonts/ibm-plex-mono.css'));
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

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Schema\Density;

->density(Density::Compact);
```

The rows of a table are already compact by default, so this changes what is around them. You may set [the density of a table](../tables/layout.md#styling-the-rows) on its own. On a touch screen, buttons stay large enough to press.

## Light and dark mode

By default, the panel follows the user's system, and users may choose another mode from their menu. The browser remembers the choice. To change the mode that the panel starts with, use `defaultThemeMode`:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Schema\ThemeMode;

->defaultThemeMode(ThemeMode::Dark);
```

If your panel only looks right in one mode, set that mode, then take the choice out of the menu using `withoutThemeSwitcher`. Every user then gets light mode here, whatever they chose before:

```php title="app/Providers/AdminPanelProvider.php"
->defaultThemeMode(ThemeMode::Light)
->withoutThemeSwitcher();
```

## Showing the environment

If your team uses a test version of the panel, it's easy to mistake it for the real one. You may show a badge and a colored line at the top using the `environmentIndicator` method:

```php title="app/Providers/AdminPanelProvider.php"
->environmentIndicator();
```

The badge is amber on staging and blue on any other environment. In production it doesn't appear. On a phone the badge is in the sidebar, and the line stays at the top.

You may decide this yourself using `environmentIndicatorUsing`. Here, the live store has a red badge, and local copies have none:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\EnvironmentIndicator;
use Halogen\Schema\Color;

->environmentIndicatorUsing(fn (string $environment): ?EnvironmentIndicator => match ($environment) {
    'local' => null,
    'production' => EnvironmentIndicator::make('Live')->color(Color::Danger),
    default => EnvironmentIndicator::of($environment),
});
```

`EnvironmentIndicator::make` takes your own text, and `color` sets its color. `EnvironmentIndicator::of` gives the badge that Halogen would show, and a red one for production.

## Changing icons

Halogen includes the icons of [Lucide](https://lucide.dev/icons). You name one by its constant, so the `shopping-cart` icon is `Icon::ShoppingCart`.

The panel also shows icons of its own, such as the one in the search field. You may replace them using the `icon` method, one place at a time:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Navigation\NavigationGroup;
use Halogen\Schema\Icon;
use Halogen\Schema\IconAlias;

->navigationGroups([
    NavigationGroup::make('Sales')->icon(Icon::ShoppingCart),
    NavigationGroup::make('Catalog')->icon(Icon::Store),
])
->icon(IconAlias::DashboardNavigationItem, Icon::ChartNoAxesColumn)
->icon(IconAlias::TablesSearchField, Icon::TextSearch);
```

The [icon list](../shared/catalog-and-icons.md) names each place you may change.

### Using your own drawings

If you need an icon that Lucide doesn't have, such as your logo, you may add an icon set. It holds the drawings, and may also say where the panel uses them:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Icons\IconSet;
use Halogen\Schema\CustomIcon;

->iconSet(
    IconSet::make('shop-icons', resource_path('icons.json'))
        ->icon(IconAlias::DashboardNavigationItem, new CustomIcon('shop-icons-mark')),
);
```

Each drawing is on a grid of 24 by 24. Its name starts with the ID of the set, so `shop-icons` has a drawing called `shop-icons-mark`. Write both in lowercase, with hyphens between words. In this sample, the file is `resources/icons.json`. The [icon list](../shared/catalog-and-icons.md) also names the SVG elements that a drawing may have.

You use the drawing anywhere with `CustomIcon`.

You may add several sets with `iconSet`. If two of them replace the same icon, the last one wins. What you set with `icon` wins over every set.

If only your own frontend components use a drawing, you may register it in the browser with `registerHalogenIcon` from `@halogenhq/core/registry`. It appears once your frontend code has loaded.

To use a set in several applications, put it in a package of its own:

```text
acme-halogen-phosphor-icons/
├── composer.json
├── icons.json
└── src/
    └── PhosphorIcons.php
```

`PhosphorIcons` has a static `make` method that returns the set, with `__DIR__.'/../icons.json'` as its drawings. An application passes `PhosphorIcons::make()` to `iconSet`.

If the set replaces all of the panel's icons, test it with `assertIconSetConforms`, which fails if a place has no icon.

## Changing the layout

### Limiting the width of pages

On a wide screen, long lines are hard to read, so pages stop at `80rem`. Dashboards and lists hold charts and tables instead of long lines, so they go on to `96rem`. You may set one width for all of them using `maxContentWidth`. The login page and other small pages stop at `24rem`, which you change using `simplePageMaxContentWidth`:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Navigation\Sidebar;
use Halogen\Schema\ScreenSize;
use Halogen\Schema\Width;

->maxContentWidth(Width::SixXl)
->simplePageMaxContentWidth(Width::Md)
->sidebar(Sidebar::make()->width('18rem')->breakpoint(ScreenSize::Md));
```

A resource or a page may have a width of its own. If a table has many columns, you may let it use the whole window:

```php title="app/Admin/OrderResource.php"
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Width;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function maxContentWidth(): Width
    {
        return Width::Full;
    }

    public function form(Columns $order): Form
    {
        return Form::make([TextInput::make($order->number)->required()]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([TextColumn::make($order->number)]);
    }
}
```

### Resizing the sidebar

The sidebar is `16rem` wide, and `3rem` when collapsed. You may change this using the `sidebar` method, with `width` and `collapsedWidth`:

```php title="app/Providers/AdminPanelProvider.php"
->sidebar(Sidebar::make()->width('18rem')->collapsedWidth('4rem'));
```

### Choosing how the sidebar collapses

Users may collapse the sidebar with the button at the top, or with `Ctrl+B` (`Cmd+B` on a Mac). Only the icons remain, and the panel remembers this on their next visit.

On a window narrower than `80rem`, the sidebar starts as its icons, which leaves more room for the page. A user who opens it finds it open on the next visit too. It also collapses while the assistant or a discussion is open beside the page. It opens again when that closes. If a user opens the sidebar meanwhile, it stays open.

If you want to hide the whole sidebar instead of keeping its icons, use `fullyCollapsible`:

```php title="app/Providers/AdminPanelProvider.php"
->sidebar(Sidebar::make()->fullyCollapsible());
```

To keep it open at all times, use `withoutCollapsing` instead.

### Opening the sidebar over the page

On a small screen there is no room beside the page, so the sidebar opens over it from a button. This happens below `64rem`, which includes a tablet held upright. Once the title has scrolled away, the top bar shows the page's name. You may choose another width using `breakpoint`:

```php title="app/Providers/AdminPanelProvider.php"
->sidebar(Sidebar::make()->breakpoint(ScreenSize::Md));
```

## Available methods

These methods belong to the panel:

| Option | Method | Does |
|---|---|---|
| Name | `brandName` | Replace the name of the application. |
| Logo | `brandLogo`, `darkModeBrandLogo`, `brandLogoCollapsed` | Set the image, and others for dark mode and the collapsed sidebar. |
| Logo size | `brandLogoHeight` | Set the height. |
| Browser icons | `favicon`, `touchIcon` | Set the icons of the tab and the home screen. |
| Installing | `manifest`, `themeColor` | Let users install the panel, and color the browser's bar. |
| Colors | `colors` | Set the palette. |
| Fonts | `font`, `monoFont`, `serifFont` | Set the fonts of text, code and serif text. |
| Spacing | `density` | Bring everything closer together. |
| Mode | `defaultThemeMode`, `withoutThemeSwitcher` | Choose the first mode, and take the choice out of the menu. |
| Environment | `environmentIndicator`, `environmentIndicatorUsing` | Mark environments other than production. |
| Icons | `icon`, `iconSet` | Replace the panel's icons and add drawings. |
| Widths | `maxContentWidth`, `simplePageMaxContentWidth` | Limit pages and small pages. |
| Sidebar | `sidebar` | Configure the sidebar. |

These belong to the values you pass:

| Option | Method | Does |
|---|---|---|
| Color roles | `primary`, `success`, `warning`, `danger`, `info`, `gray` | Change one of the six colors. |
| Your own color | `register` | Add a color under a name. |
| Browser color | `ThemeColor::make`, `dark` | Set the color, and one for dark mode. |
| Font | `Font::make`, `url` | Name a font and its stylesheet. |
| Environment badge | `EnvironmentIndicator::make`, `EnvironmentIndicator::of`, `color` | Set the text and color of the badge. |
| Sidebar width | `width`, `collapsedWidth` | Set the width when open and collapsed. |
| Sidebar collapsing | `fullyCollapsible`, `withoutCollapsing` | Hide the whole sidebar, or keep it open. |
| Small screens | `breakpoint` | Choose when the sidebar opens over the page. |
