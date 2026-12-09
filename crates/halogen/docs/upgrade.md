# Upgrade guide

This guide has one section for each minor version of Halogen. A section lists the changes your application makes to upgrade to that version, and how likely each change is to affect you.

Everything Halogen releases carries one version. Your application depends on two of its crates, `halogen` and the panel's renderer, `halogen-react`, and upgrades them together. When it also builds frontend code of its own, a [custom theme](panel.md#custom-theme) or an [asset module](plugins.md#asset-modules), the npm packages that code builds against, `@halogenhq/core` and `@halogenhq/react`, move to the same version.

## Which releases ask for changes

A patch release, such as 0.1.1, never asks for a change. Before 1.0, a minor release, such as 0.2, may change Halogen's public API, so Cargo treats it as incompatible: an application that requires `halogen = "0.1"` stays on the newest 0.1 release until you raise the requirement. From 1.0 on, a minor release deprecates a name before a later one removes it, as the [version support policy](version-support.md#renames-and-upgrades) describes.

## Upgrading

1. In your application's `Cargo.toml`, raise `halogen` and `halogen-react` to the version you upgrade to, and `@halogenhq/core` and `@halogenhq/react` in its `package.json` when it has frontend code of its own. Each `halogen-react` requires the `halogen` of its own release, so a renderer's crate left on an older minor release brings that older `halogen` along, and `.renderer::<React>()` doesn't compile until both crates match.
2. Make the changes in the section of each minor version from yours to the one you upgrade to.
3. Run `cargo test`. Its `panel_boots` test runs the [boot check](testing.md#the-boot-check) on your panel, which also refuses a renderer built for another schema version than `halogen`'s and names the version it needs.
4. Deploy as usual (see [Deployment](deployment.md)). The renderer's bundle is embedded in `halogen-react`, so the panel's frontend changes with the crate and the deploy has no asset step.

## 0.2

In 0.2, Halogen runs on Laravel for Rust 0.3, what a page holds lays out by the width of its own region rather than the window's, the panel draws on shadcn/ui's tokens and the registry's components as the registry ships them, and lists, headers, modals and forms take one layout at every width. Most applications upgrade Laravel for Rust as its own guide says, turn on Halogen's `database` feature, change a few imports and calls that named a breakpoint, and look over their pages once.

### Laravel for Rust 0.3

**Likely.** Halogen 0.2 requires `laravel-rust` 0.3.0 or later, below 0.4. Raise it with Halogen and make the changes of the framework's [upgrade guide for 0.3.0](https://github.com/laravel/rust-framework/blob/0.x/docs/upgrade.md#v0-3-0) first: among them, a migration takes `&mut Transaction<'_>` rather than `&mut AnyTransaction<'_>`, and `laravel::db::sqlx` is gone. The migrations that `halogen:install` writes take `Transaction`, and one that it wrote for 0.1 changes as your own do.

**Likely.** The fields, columns and entries over a JSON column, `laravel::db::Json`, sit behind Halogen's `database` feature: a `KeyValue`, a `Repeater`, a `Builder`, a `Slider` over a pair, a multiple `Select`, a `CheckboxList` or `ToggleButtons` over a list, a `TagsInput` or a `FileUpload` over a JSON list, `TextColumn::list`, `ImageColumn::stacked`, a `ColorColumn` or an `IconColumn` over a list, `KeyValueEntry` and `RepeatableEntry::new`. laravel-rust 0.3 builds its JSON type only beside a driver feature, which your application enables, so Halogen leaves the feature to you. An application with such a column adds it, and without it a field on the column fails to compile, saying that the field can't take the column's type (see [Cargo features](installation.md#cargo-features)):

```toml
[dependencies]
halogen = { version = "0.2", features = ["database"] }
```

**Possible.** A column that holds any JSON, such as a `RichEditor`'s TipTap document or a `CodeEditor`'s JSON, is a `serde_json::Value`, which laravel-rust 0.3 stores as it is, where 0.1 took a `Json<Value>`. Change the model's field from `Option<Json<Value>>` to `Option<Value>`, and drop the `Json(..)` around its values and the `.0` that read them.

**Possible.** A request whose CSRF token expired gets laravel-rust 0.3's `403` with an `X-CSRF-Error: token-mismatch` header, where 0.1 got a `419`. During a visit the panel still keeps the page and shows its toast, in Halogen's wording, so an `error_notification` for `419` words nothing and goes; a panel `without_error_notifications()` renders the framework's `403`. A test that asserted a `419` for a request without its token asserts the `403` and the header instead. A policy's `403` never shows the expired page's toast.

**Unlikely.** In debug mode, the framework's error page of a server error goes out under the panel's Content Security Policy, since laravel-rust 0.3 puts the request's nonce on its inline script and styles; in 0.1 it went out without the policy.

### Layout by container size

**Likely.** `halogen::schema::Breakpoint` and `Breakpoints<T>` are gone. Everything that a page holds names a `ContainerSize`, the width of the region it sits in, and gives values by size through `Responsive<T>` (see [Layouts](fields.md#layouts)). Both are in `halogen::form`, `halogen::table`, `halogen::widgets` and `halogen::schema`.

| 0.1 | 0.2 |
|---|---|
| `Breakpoints { md: Some(2), xl: Some(3), ..Breakpoints::default() }` | `Responsive::new(1).at(ContainerSize::Md, 2).at(ContainerSize::Xl, 3)`, or a bare `3` |
| `Flex::new().from(Breakpoint::Xl)` | `Flex::new().from(ContainerSize::Xl4)` |
| `Split::new(..).from(Breakpoint::Md)` | `Split::new(..).from(ContainerSize::Sm)` |
| `labeled_from(Breakpoint::Md)` | `labeled_from(ContainerSize::Md)` |
| A column's `visible_from(Breakpoint::Md)` | `visible_from(ContainerSize::Xl3)`, measured on the table |
| A widget's `visible_from(Breakpoint::Md)` | `visible_from(ContainerSize::Lg)`, measured on the dashboard's grid |
| `Sidebar::new().breakpoint(Breakpoint::Md)` | `Sidebar::new().breakpoint(ScreenSize::Md)`, from `halogen` |
| `fn columns() -> Breakpoints<u8>` of a `Dashboard` | `fn columns() -> Columns`, as `3.into()` |

A breakpoint measured the window, and a container size measures a region that is narrower: the sidebar, the page's padding and any aside take their share. A window's `md`, 48 rem, leaves a page's content about 32 rem to 40 rem wide, so pick each size by the region's width rather than translating the breakpoint's name. A `Flex` row that was `Breakpoint::Xl` keeps its look at about `ContainerSize::Xl4`. The sidebar alone keeps a window breakpoint, `ScreenSize`, and defaults to `Lg`.

**Likely.** A bare count of columns follows one rule everywhere: `columns(n)` shows as many of its `n` columns as keep at least 14 rem each in the container, one below `md`, two from `md`, three from `2xl`, four from `4xl`, five from `6xl` and all of them from `7xl`. In 0.1, `columns(3)` gave three columns from the window's `sm` up, so a form, a fieldset, a grid of checkboxes or the filters form in a narrow region stacks in 0.2 where 0.1 squeezed it. Remove any `Breakpoints` you wrote only to stack a grid on phones, since the rule does that. Where a grid wants other steps, give them with `Responsive`, which holds as written. Everything that took `impl Into<Breakpoints<u8>>` takes `impl Into<Columns>`: a form's, a layout's and a section's `columns`, a radio's, a checkbox list's and toggle buttons' `columns`, a repeater's `grid`, `block_picker_columns`, `FiltersGrid::new`, `filters_form_columns` and `content_grid`.

**Possible.** A bare `column_span(n)` and `column_start(n)` hold at every size, where in 0.1 they held from the window's `sm` up. A span wider than its grid fills the grid, so a stacked grid shows no difference; a `column_start` that should apply only side by side takes a `Responsive` instead. Every component also takes `column_order` in 0.2, which moves it within its grid at the sizes it names.

**Possible.** Defaults that measured the window measure the container: a section's `aside()` sets its heading beside its content once the section is `3xl` wide, 48 rem, and `inline_label()` sets the labels beside their inputs once the field's container is `sm` wide, 24 rem. Vertical tabs still follow the window's `md`.

### Lists

**Likely.** The filters show in a popover behind a Filters button unless `filters_layout` says otherwise, where 0.1 showed up to three above the table. The filters form lays out in `columns(4)`, under the 14 rem rule, in a popover sized to its columns. Above and below layouts show from the list's `3xl` width, and the aside layouts from `4xl`; a narrower list falls back to the Filters button. A list that relied on its filters showing above the table sets `.filters_layout(FiltersLayout::AboveContent)` (see [Layout](filters.md#layout)).

**Likely.** The list's toolbar is one row: the search, the toolbar's actions that run on no record, Filters and a View button, which holds the sort, the group, the column manager and the saved views. The "Group by" select and the Columns and Views buttons above the table are in that menu. Bulk actions show only once rows are selected, in a selection bar that takes the toolbar's row, so no bulk button waits disabled before a selection (see [The selection bar](actions.md#the-selection-bar)). A browser test that clicked those controls finds them in the View menu or the selection bar.

**Likely.** A card on a phone shows a title, a badge, a description and two facts of meta, rather than every visible column with its label. The table places its columns itself, from the record's title, its first badge column and the columns after the title. When a list's cards need other values, place them with `card_title()`, `card_description()`, `card_badge()` and `card_meta()`; once any column takes a place, the card shows only the placed ones (see [Phones and cards](columns.md#phones-and-cards)).

**Possible.** A row's inline action shows its icon alone, named by its label, in a table narrower than `4xl`, unless the action sets `labeled_from`. The pager lays itself out by its own width, so the page buttons show from `5xl` and the page field from `6xl`.

### Headers, modals and toasts

**Likely.** A page's header has one primary action, filled at the end of its row: the list's New, the View page's Edit, or a custom or schema page's first action with a color. The others are outlined and move into a "More" menu as they stop fitting, with destructive actions apart at its end. A create or edit page fills none, since its Save is primary. An action that relied on its own color to stand out in the header keeps its color in the menu.

**Possible.** Every action's modal has a width in the schema: `Width::Medium` for a confirmation or a slide-over, and `Width::TwoExtraLarge` for one with fields, content or footer actions. Set `modal_width` where a modal needs another. `modal_icon` defaults to a warning sign only on a danger action, and `modal_icon_color` to the action's own color. Below the window's `sm`, every modal but a slide-over opens as a sheet from the bottom, as do the option forms of relationship selects and the rich editor's block forms.

**Unlikely.** Toasts rise above a form's sticky bar of buttons rather than over it.

### Forms and values

**Possible.** A number input over a column that isn't an `Option`, of an integer, a float or a `Decimal`, is required wherever its page writes it without a default, since an empty input can't write it. A form that left such a field optional and relied on a database default gives the field a `default` instead.

**Possible.** Numbers, in columns, entries, fields and widgets, are written in the panel's locale rather than the viewer's browser's. A column's `locale("vi-VN")` still wins.

**Unlikely.** A page's form and its View page draw each section as a card and put the fields between sections in a card of their own. Read-only and disabled inputs look apart: a read-only one on a clear surface in a dashed edge, a disabled one on the inset surface.

### Shell

**Likely.** The user menu is the user's avatar at the end of the bar above the page, where 0.1 put it at the foot of the sidebar. `user_menu_position(UserMenuPosition::Sidebar)` puts it back. The bar also holds a search field that opens the command palette.

**Likely.** The panel is `Density::Comfortable` unless `density(Density::Compact)` says otherwise, and comfortable controls are 36 px high where 0.1's were 32 px. A team that preferred the tighter look sets `.density(Density::Compact)` (see [Density](panel.md#density)).

### Theme and frontend code

**Possible.** The tokens take shadcn/ui's names, with Halogen's additions (see [Design tokens](panel.md#design-tokens)). In a custom theme or a component of your own:

- `--input-border` and the `border-input-border` utility are gone: a control's boundary is `--input`, as `border-input`.
- `text-sm` is Tailwind's 14 px on a 20 px line, where 0.1 set it to 13 px. Use the type roles, `text-small`, `text-label`, `text-section-title`, `text-page-title` and `text-stat`, for the panel's own sizes.
- The radius scale derives from shadcn's `--radius`, so `rounded-md` and `rounded-lg` differ from 0.1's.

Rebuild the custom theme after upgrading, as after every Halogen update.

**Possible.** `@halogenhq/react` 0.2 doesn't export `useIsMobile`; `useIsBelow('md')` answers the same question for any of the theme's breakpoints. The UI primitives are exactly what the shadcn registry writes for its `ui-sdk-nova` style, so a component that styled one of them through a class that Halogen's copy added sets that class itself. The package also exports the page patterns, such as `PageHeader`, `Section`, `Toolbar` and `EmptyState` (see [UI primitives](panel.md#ui-primitives)).

### Resources and actions from earlier in the release

**Unlikely.** A numbered list carries its total in the URL as `total` when the pager turns a page, a search matches a relationship's column through the related records' keys, and a relation manager deletes its rows into the trash when the related resource soft-deletes. None of these changes an API, but a test that asserted the old query string or a hard delete updates its expectation.

## 0.1

The first release, with nothing to upgrade from.
