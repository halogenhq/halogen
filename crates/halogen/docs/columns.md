# Columns and tables

- [Introduction](#introduction)
- [Available columns](#available-columns)
- [Options of every column](#options-of-every-column)
- [Text columns](#text-columns)
  - [Dates and times](#dates-and-times)
  - [Numbers](#numbers)
  - [Lists](#lists)
  - [Markdown and HTML](#markdown-and-html)
- [Cells that follow their record](#cells-that-follow-their-record)
- [Relationship columns](#relationship-columns)
- [Icon and image columns](#icon-and-image-columns)
- [Color columns](#color-columns)
- [Editable columns](#editable-columns)
- [Column groups and headers](#column-groups-and-headers)
- [The table's look](#the-tables-look)
- [Wide tables](#wide-tables)
- [Phones and cards](#phones-and-cards)
  - [Layouts of cards](#layouts-of-cards)
- [Search](#search)
  - [Case and accents](#case-and-accents)
  - [Search modes](#search-modes)
  - [Searching one column](#searching-one-column)
  - [Searching through a method](#searching-through-a-method)
- [Sorting](#sorting)
- [Grouping](#grouping)
- [Tabs](#tabs)
- [Pagination](#pagination)
  - [Counting the records](#counting-the-records)
  - [Pages without a count](#pages-without-a-count)
  - [Infinite scroll](#infinite-scroll)
- [Client-side tables](#client-side-tables)
- [Empty states and polling](#empty-states-and-polling)
- [Rows and selection](#rows-and-selection)
  - [Opening a record](#opening-a-record)
  - [What a click on a row does](#what-a-click-on-a-row-does)
  - [Expanding a row](#expanding-a-row)
  - [The keyboard](#the-keyboard)
  - [Row actions](#row-actions)
  - [Selecting records](#selecting-records)
- [Read-only tables](#read-only-tables)
- [The viewer's layout](#the-viewers-layout)
- [Tables from other sources](#tables-from-other-sources)

## Introduction

A resource's list page shows the table that the resource's `table` method builds. The table holds the columns and everything around them: the [filters](filters.md), the tabs, the search, the sort, the groups and the pagination. `columns` takes a tuple of up to 32 columns of any mix of kinds, or an array or a `Vec` of columns of one kind. Each call adds its columns after the ones already declared, and so do [`column_group`](#column-groups-and-headers) and [`columns_layout`](#layouts-of-cards).

Columns are typed. Each one names a column of the model, such as `Post::title`, never a string. Its formatting options exist only where the value's type suits them: `date_time()` compiles on a timestamp or a date, `money("VND")` on a number, `bulleted()` on a list and `IconColumn::boolean()` on a `bool`. Any of them on another type is a compile error.

A list keeps its whole query in its URL, as in `/admin/posts?search=rust&sort=-published_at,title&group=stage&filter[stage][]=draft&page=2`. A bookmark, or a link that one colleague sends another, therefore opens the same filtered list. The server reads only what the table declares: its searchable and sortable columns, its column searches, its sort methods, its groups, its filters and its tabs, beside the page, the page size and the total that a page carries (see [Counting the records](#counting-the-records)). It ignores every other parameter.

The browser remembers each user's last query of every list. Coming back to a list without a query, from the sidebar or after a save or a delete, brings that query back. A list that loads from its address, through a bookmark or a reload, shows what the address asks for. The browser keeps all of this under the user's ID: the queries of their lists, the [layouts](#the-viewers-layout) of their tables, the lists whose [polling](#empty-states-and-polling) they paused and the records they opened last. Someone else on the same browser sees none of it, and logging out erases it.

A panel with [saved views](panel.md#saved-views) puts a Views menu in every list's View menu. There, each user keeps the list's query and its [column layout](#the-viewers-layout) under a name, shares a view when the resource's policy allows, and marks one view as the list's default. The default view applies whenever the list opens without a query, ahead of the query that the browser remembers: the list opens on the view's query, and the address shows it. `.without_saved_views()` leaves a list without the menu.

A list whose searches are private calls `.without_query_persistence()` and remembers no query. The Forge's staff look subscribers up by email address, so the browser forgets those searches as soon as they leave the list, and the list keeps no saved views either.

A resource that [soft-deletes](resources.md#soft-deletes) its records leaves the records in its trash out of the list and its tabs' counts. A [trashed filter](filters.md#trashed-filters) brings them back into view.

While a search, a filter, a tab, a sort, a group or a page loads, the rows in view dim but stay where they are until the next rows replace them. Once the records have held still for half a second, screen readers hear what the table holds through the pagination's summary, as "Showing 1 to 10 of 12 results", so a search typed letter by letter is announced once. A long page draws its first 20 rows at once and the others just after.

## Available columns

| Column | Shows | Options of its own |
|---|---|---|
| `TextColumn` | A column of any type | `sortable`, `searchable` (on text), `searchable_individually` and `without_global_search` (on text), `without_search_folding`, `sort_collation`, `description`, `limit`, `words`, `wrap`, `line_clamp`, `size`, `weight`, `font_family`, `copyable`, `badge`, `color`, `colors`, `labels`, `prefix`, `suffix`, `placeholder`, `default`, `icon`, `tooltip`, `action::<A>()`, `without_click`, and the [closures](#cells-that-follow-their-record) `description_using`, `tooltip_using`, `color_using` and `icon_using`; on text, `markdown`, `html` and `separator`; on a number, `numeric(0)`, `money("VND")`, `divide_by`, `locale` and `compact`; on a `Timestamp`, `civil::Date` or `civil::DateTime`, `date`, `date_time`, `time`, `since`, `date_style`, `time_style`, `timezone` and their tooltips; on a list such as `Json<Vec<String>>`, `list`, `bulleted`, `limit_list(2)` and `expandable_limited_list` |
| `TextColumn::relationship(Post::user, User::name)` | A column of the related record | Those of `TextColumn`; `sortable` only through a `#[belongs_to]` relation |
| `TextColumn::count(Post::comments)` | The number of related records | Those of `TextColumn` |
| `TextColumn::exists`, `sum(User::posts, Post::fee)`, `avg` | Whether there is any related record, as Yes or No, or the sum or the average of a column of the related records | Those of `TextColumn`, except `sortable` and the searches |
| `TextColumn::computed("name", \|subscriber: &Subscriber\| ..)` | A value that a closure computes from the record | Those of `TextColumn`, with `sortable_by([..])` in place of `sortable` and `searchable_by([..])` in place of `searchable` |
| `IconColumn` | A column of any type, drawn as icons | `sortable`, `icons`, `colors`, `size`, `tooltip_using`, `color_using`, `icon_using`; on a `bool`, `boolean`, `true_icon`, `false_icon`, `true_color`, `false_color` |
| `IconColumn::list(Meetup::audiences)` | A list, drawn as an icon for each item | Those of `IconColumn` except `sortable`, and `wrap` |
| `IconColumn::exists(Meetup::agenda_items)` | Whether there is any related record, as a check or a cross | Those of a boolean `IconColumn`, except `sortable` |
| `ImageColumn` | The URL or path of an image, a list of them, or an `Option` of one | `alt` or `decorative`, one of which is required; `sortable`, `circular`, `square`, `image_height`, `image_width`, `image_size`, `default_url`, `disk`, `visibility`; on a list, `stacked`, `ring`, `overlap`, `limit` and `wrap` |
| `ColorColumn` | A CSS color, a list of them, or an `Option` of either, drawn as swatches | `sortable`, `searchable`, `copyable`; on a list, `wrap` |
| `ToggleColumn` | A `bool`, as a switch that writes it | `sortable`, `on_icon`, `off_icon`, `on_color`, `off_color`, `without_optimistic` |
| `CheckboxColumn` | A `bool`, as a checkbox that writes it | `sortable`, `without_optimistic` |
| `SelectColumn` | A column of a few values, such as an enum, as a select that writes it | `options` or `enum_options`, `sortable`, `searchable` (on text), `disable_option_when`, `searchable_options`, `placeholder`, `without_selectable_placeholder`, `without_optimistic` |
| `TextInputColumn` | Text, a number, a `Decimal` or an IP address, as an input that writes it | `sortable`, `searchable` (on text), `email` (on text), `input_mode`, `step` (on a number), `placeholder`, `prefix`, `suffix`, `prefix_icon`, `suffix_icon`, `prefix_icon_color`, `suffix_icon_color`, `without_optimistic` |

The last four are [editable columns](#editable-columns), whose cells write the record.

A column over a JSON list, `laravel::db::Json`, such as `TextColumn::list`, `ImageColumn::stacked` or a `ColorColumn` of several colors, needs Halogen's [`database` feature](installation.md#cargo-features), since laravel-rust builds that type only beside the application's driver.

When no column here draws a cell the way it should look, a [custom column](plugins.md#custom-fields-columns-and-entries) does. Its Rust type names a component and types the props that the component receives. The application's asset module draws its cells, either as a component of the panel's [renderer](renderers.md), a React component under `halogen-react`, or as a custom element, which needs no framework and works under any renderer. On The Forge's venues list, one such column links each venue's coordinates to the map.

## Options of every column

Every kind of column takes these options:

- `label` gives the header in plain words, or as a key of the application's [catalog](panel.md#languages), which heads the column in the user's language. A column without a label is headed by its name in sentence case.
- `header_tooltip` puts a help button beside the header, whose accessible name is the explanation it holds. The explanation shows while the pointer rests on the button or the keyboard focuses it, and a press on the button shows or hides it, so it also works on a touch screen.
- `toggleable()` lets each user hide the column in the column manager, and `toggleable_hidden_by_default()` keeps it hidden until a user chooses to show it (see [The viewer's layout](#the-viewers-layout)).
- `alignment(Alignment::Center)` places the content within each cell, and `width("8rem")` fixes the column's width. `visible_from(ContainerSize::Md)` shows the column only once the table is that wide, 28 rem for `Md`, measured on the table's own frame rather than the window, so a column shows alike on a list page, in a [relation manager](resources.md#relation-managers) beside a form and in a [table widget](panel.md#widgets) on half a dashboard. `ContainerSize` runs from `Xs`, 20 rem, to `Xl7`, 80 rem, as [Layouts](fields.md#layouts) lists.
- `wrap_header()` breaks a long header over several lines instead of widening the column. `vertical_alignment(VerticalAlignment::Start)` keeps the cells' content at the top of a row that a taller cell stretches, or at its bottom with `End`, where it otherwise sits in the middle. `grow()` gives the column the width that the other columns leave over (see [Column groups and headers](#column-groups-and-headers)).
- `sort_nulls(Nulls::First)` puts the records without a value first when the list sorts by the column (see [Sorting](#sorting)).
- `visible_when(PostPolicy::view_fee)` shows the column only to the users whom a `#[policy]` method without a record allows, and `hidden()` shows it to nobody.

A column that a user may not see leaves nothing of itself on that user's page. The server removes its values from the records before it sends them, its [closures](#cells-that-follow-their-record) don't run, and the user can't search, sort or filter the list by it. The Forge keeps what it pays its writers out of the writers' sight this way.

## Text columns

`TextColumn` draws its value as text, shaped by its options. A boolean reads Yes or No in the viewer's language, unless `labels` gives `true` and `false` words of their own. Dates, numbers, lists and rich text have subsections below.

`badge()` draws the value as a badge, which stays gray until `color` or `colors` colors it, and `labels` shows a label in place of the value. `colors` and `labels` both take pairs of a value, typed as the column's values, and what that value shows, as `(true, Color::Success)` on a `bool` column, the way an `IconColumn` keys its `icons` and `colors`. When two pairs name one value, the later pair wins. A `halogen::Color` is `Primary`, `Gray`, `Success`, `Warning`, `Danger` or `Info`, each following the panel's [brand colors](panel.md#branding-and-theme).

An enum can provide the labels, the colors and the icons at once. For an enum that implements `halogen::HasOptions`, `Stage::options()` gives the labels, and for one that derives `halogen::HasColor` or `HasIcon`, `Stage::colors()` and `Stage::icons()` give the colors and the icons (see [Choices](fields.md#choices)). A post's stage then looks the same in the form, in the list and on the View page.

The other options shape each cell:

- `description(Post::excerpt)` reads another column of the record and shows it under the value, small and muted.
- `limit(60)` cuts long text to that many characters and `words(12)` to that many words, and the whole text shows on hover either way. `wrap()` lets the text run onto several lines, and `line_clamp(2)` onto that many at most.
- `size(TextSize::ExtraSmall)` sets the text's size, from `ExtraSmall` to `Large`, where the table's default is `Small`. `weight(FontWeight::SemiBold)` sets its weight, from `Thin` to `Black`, and `font_family(FontFamily::Mono)` picks one of the panel's `Sans`, `Serif` and `Mono` fonts.
- `prefix` writes text before the value and `suffix` after it, and `icon` puts an icon in front of it. `tooltip` turns the value into a button that explains every cell on hover or focus.
- `copyable()` adds a copy button to the cell. Editors use it on the tags list to take a hashtag for a social post.
- `placeholder("Uncategorized")` fills an empty cell with muted text. `default(0)` fills it with a value of the column's type instead, which the column formats like any other value.
- `action::<Approve>()` turns the value into a button that runs one of the resource's [record actions](actions.md#record-actions) on its row, for a value that stands for one action, such as a pending status that a click approves. A row that doesn't offer the action, or on which it is disabled, shows the plain value. A screen reader names the button by the value and the action, as "Pending: Approve". When the action isn't among the resource's `record_actions`, the panel refuses to boot.
- `without_click()` takes the column's cells out of the row's click behavior (see [What a click on a row does](#what-a-click-on-a-row-does)), so a user can select and copy their text.

The buttons of `tooltip`, `copyable()` and `action` sit inside the cell. A column with any of them, or with `without_click()`, therefore never carries the row's link (see [Opening a record](#opening-a-record)).

The Forge's widest table is the posts list, which uses many of these options. It colors each post's stage, names its author and its category, pins the featured posts, puts the columns of a post's publication under one heading, and shows the fee to admins alone. Its rows can be selected for "Copy category to selected" (see [Selecting records](#selecting-records)). Its column manager is a modal that lists the columns in two columns (see [The viewer's layout](#the-viewers-layout)), a Viewer reads it [read-only](#read-only-tables), and when it is empty it offers to sync the syndication partners' feed (see [Empty states and polling](#empty-states-and-polling)):

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{
    Alignment, ColumnGroup, ColumnManagerLayout, ContainerSize, FontFamily, FontWeight, IconColumn, ImageColumn, Table,
    TextColumn, TextSize,
};
use halogen::{HasColor, HasOptions, Icon};

use crate::admin::actions::SyncPartnerFeed;
use crate::models::{Category, Post, PostPolicy, Stage, User};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((
                TextColumn::new(Post::id).label("ID").sortable().toggleable(),
                TextColumn::new(Post::title)
                    .description(Post::excerpt)
                    .weight(FontWeight::SemiBold)
                    .icon_using(|post: &Post| post.featured.then_some(Icon::Pin))
                    .sortable()
                    .searchable(),
                TextColumn::new(Post::slug)
                    .font_family(FontFamily::Mono)
                    .size(TextSize::ExtraSmall)
                    .toggleable(),
                TextColumn::new(Post::stage)
                    .badge()
                    .labels(Stage::options())
                    .colors(Stage::colors())
                    .toggleable(),
                TextColumn::relationship(Post::user, User::name).label("Author").sortable().searchable(),
                TextColumn::relationship(Post::category, Category::name)
                    .label("Category")
                    .placeholder("Uncategorized"),
            ))
            .column_group(ColumnGroup::new(
                "Publishing",
                (
                    IconColumn::new(Post::published).boolean().alignment(Alignment::Center),
                    TextColumn::new(Post::published_at).date_time().since_tooltip().sortable(),
                    TextColumn::new(Post::expires_on).date().toggleable(),
                ),
            ))
            .columns((
                TextColumn::new(Post::reading_time)
                    .numeric(0)
                    .suffix(" min")
                    .tooltip("Counted from the content")
                    .visible_from(ContainerSize::Xl3)
                    .toggleable_hidden_by_default(),
                // Staff writers' posts carry no fee, and show ₫0. The magazine pays in Vietnam, so
                // the fee reads as its writers' invoices write it. Only admins see pay.
                TextColumn::new(Post::fee)
                    .money("VND")
                    .locale("vi-VN")
                    .default(0)
                    .visible_when(PostPolicy::view_fee),
                TextColumn::count(Post::comments).label("Comments").numeric(0),
                // Covers are landscape, as the website crops them.
                ImageColumn::new(Post::cover).alt("Cover").disk("local").image_width(48).image_height(32),
            ))
            .selectable()
            .column_manager_layout(ColumnManagerLayout::Modal)
            .column_manager_columns(2)
            .read_only_when(PostPolicy::read_only)
            .empty_state_action::<SyncPartnerFeed>()
    }
}
# fn main() {}
```

### Dates and times

`date_time`, `date` and `time` format a timestamp in the viewer's locale and the [panel's time zone](panel.md#time-zones). `since` tells how far the moment is from the present, before or after it, as "3 days ago". Without one of them, a timestamp shows as it is stored.

- `date_style(DateStyle::Full)` sets how much of the date is written out, from `Short`, "3/4/26", to `Full`, "Wednesday, March 4, 2026", and `time_style` does the same for the time. A date is `Medium` and a time `Short` when neither is set.
- `date_tooltip()`, `date_time_tooltip()`, `time_tooltip()` and `since_tooltip()` show the moment in another form when the value is hovered or focused, such as the exact time behind a `since`, or how long ago behind a `date_time`.
- `timezone("America/New_York")` shows a timestamp in that IANA zone rather than the panel's, for a moment that belongs to a place. The Forge's newsletter issues show their send time in the newsletter's zone this way, wherever their editor is. A zone that the IANA database lacks stops the panel's boot.

A calendar date or a wall time, `civil::Date` or `civil::DateTime`, has no zone and reads the same for every viewer, so `timezone` on one stops the panel's boot.

### Numbers

`numeric(2)` shows a number with that many decimals in the panel's locale (see [Languages](panel.md#languages)), so a number reads alike in a form, a column, a card and a widget, whatever the viewer's browser. `money("VND")` shows it as an amount of that ISO 4217 currency, with as many decimals as the currency uses unless `numeric` sets another number. A currency code that isn't three letters stops the panel's boot. Without one of them, a number shows as it is stored.

- `divide_by(100)` divides the number before it shows, for amounts stored in cents. Exports divide it the same way. A division by 0 stops the panel's boot.
- `locale("vi-VN")` formats the number by that BCP 47 locale rather than the panel's, for figures that readers expect in one country's notation. A value that isn't a language tag stops the panel's boot.
- `compact()` shortens the number, as "1.2K" or "₫12M", for figures that matter for their size rather than their digits.

A formatted number sits at the end of its cell.

### Lists

The items of a list show with commas between them. `list()` gives each item its own line, and `bulleted()` puts a bullet before each. `limit_list(2)` shows that many items and then the count of the others, and `expandable_limited_list()` adds a button under the list that shows the others and hides them again. With `badge()`, every item is a badge.

`separator(",")` cuts a text column into items at each separator, for a column that keeps its items in one string. The items then show as any list's do.

### Markdown and HTML

`markdown()` renders a text column as Markdown, and `html()` as HTML. The server turns the text into HTML and cleans it with the [rich editor's](fields.md#files-and-rich-content) allow-list before any page receives it, so a `<script>` or an `onerror` that a reader wrote never reaches the browser. Emphasis, code and links remain, and `line_clamp` keeps a long text to its first lines. The rendered HTML may hold links of its own, so such a column never carries the row's link.

Readers of The Forge write their comments in Markdown, and the moderation queue under [Tabs](#tabs) shows the first two lines of each with `markdown().line_clamp(2)`.

## Cells that follow their record

A fixed option looks the same in every cell of its column. Four closures let each record's cell look its own way:

- `description_using(|comment: &Comment| comment.author_email.clone())` writes the line under the value from the record, where `description` reads a fixed column;
- `tooltip_using` gives the value its own text on hover and focus, where `tooltip` gives one text for all;
- `color_using(|meetup: &Meetup| ..)` picks each value's `Color`, which `color` and `colors` otherwise fix by value;
- `icon_using(|post: &Post| post.featured.then_some(Icon::Pin))` picks the `Icon` in front of each value, where `icon` sets one for all.

A `TextColumn` takes all four. An `IconColumn` takes `tooltip_using`, `color_using` and `icon_using`, which win over the icons and colors that it keys by value. Each closure returns an `Option`, and for `None` the cell keeps what the column's fixed options give it.

The closures run on the server, on the whole record, once for each row of the page in view. They can therefore read columns that the table doesn't show, such as the email address under a commenter's name, and those columns never leave the server. They return a typed color or icon, never a CSS class, so every cell stays within the panel's design and its Content Security Policy. What they return travels with its row under the row's `$cells` key, and a cell that no closure changed adds nothing to it. [`record_color`](#the-tables-look) does the same for a whole row.

## Relationship columns

`TextColumn::relationship(Post::user, User::name)` follows a relation and shows a column of the related record, or a blank cell when there is none. It searches through any kind of relation (see [Search](#search)), but sorts only through a `#[belongs_to]` relation, whose foreign key is on the record itself. A sortable column through any other kind stops the panel's boot.

When a relation leads to many records, these constructors sum them up as one value:

- `TextColumn::count(Post::comments)` counts them, and is the one summary that a user can sort by.
- `TextColumn::exists` tells whether there is at least one, as Yes or No in the viewer's language. `IconColumn::exists` tells it with a check or a cross, which `true_icon`, `false_icon`, `true_color` and `false_color` restyle.
- `TextColumn::sum` adds up one of their columns, and shows 0 for a record without any.
- `TextColumn::avg` averages one of their columns, and stays blank when none of them has a value.

`exists`, `sum` and `avg` can't be sorted or searched by. Whatever the number of rows, a page reads their related records or aggregates in one more query, not one query per row. The Forge's staff list sums up each writer's work this way. A tooltip on the Fees header explains the sum, the long "Average reading time" header wraps above its narrow figures, and borders between the columns help the eye read across:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Post, PostPolicy, User, UserPolicy};

#[halogen::resource(model = User, policy = UserPolicy, slug = "staff", record_title_attribute = User::name)]
impl StaffResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((TextInput::new(User::name).required(),))
    }

    fn table(table: Table<User>) -> Table<User> {
        table
            .columns((
                TextColumn::new(User::name).sortable().searchable(),
                TextColumn::count(User::posts).label("Posts").sortable(),
                TextColumn::sum(User::posts, Post::fee)
                    .label("Fees")
                    .money("VND")
                    .header_tooltip("What the magazine paid for their posts")
                    .visible_when(PostPolicy::view_fee),
                TextColumn::avg(User::posts, Post::reading_time)
                    .label("Average reading time")
                    .wrap_header()
                    .numeric(1)
                    .suffix(" min")
                    .toggleable(),
            ))
            .column_borders()
    }
}
# fn main() {}
```

## Icon and image columns

`IconColumn` draws each value as an icon, picked by `icons` and colored by `colors`. A value without an icon leaves its cell empty. An icon is a lucide icon, as `Icon::MapPin`, or one that the application's asset module registers under a name, which the column gives as `Icon::custom("brand-mark")` (see [Icons](panel.md#icons)). `size(IconSize::Small)` sizes the icons, from `ExtraSmall`, 12 pixels, to `TwoExtraLarge`, 32. Without it they are `Large`, 20 pixels.

On a `bool` column, `boolean()` draws `true` as a check in the success color and `false` as a cross in the danger color, which screen readers read as Yes and No in the viewer's language. `true_icon`, `false_icon`, `true_color` and `false_color` restyle either side, and any one of them makes the column boolean by itself. `IconColumn::exists` draws the same pair to tell whether a record has related records (see [Relationship columns](#relationship-columns)).

`IconColumn::list(Meetup::audiences)` draws an icon for each item of a list, with its icons and colors keyed by item, all on one line, or over several with `wrap()`. Screen readers name each icon by its item, so the icons say what the list holds.

`ImageColumn` shows an image: the one at its column's URL, or, with `disk`, the file at its column's path on that disk, where a `FileUpload` stores it.

- Files on the `public` disk load from their public URLs. Files on any other disk load from signed URLs that last 30 minutes, which the panel signs only for the records that the user may view. `visibility` picks one of the two outright.
- The column doesn't compile until it says what its images mean: `alt` gives the text that screen readers read in the image's place, and `decorative()` marks images that add nothing to what the row says.
- `image_height` sets the images' height in pixels, 40 by default, and `image_width` their width, without which each image keeps its proportions; `image_size` sets both. `circular()` crops them round and `square()` square. `default_url` gives an image to the records without one, as The Forge's staff list does for staff who haven't uploaded a portrait.
- Several images show side by side, and over several lines with `wrap()`. `stacked()` lays each over the one before it by 8 pixels, or by what `overlap` sets, inside a ring of the page's background that sets it apart from its neighbor. The ring is 2 pixels wide unless `ring` sets 0 to 8. `limit(3)` shows that many images and then the count of the others.

A row of the meetups list says whether the meetup is online or at a venue, how full it is, whom it is for and whether its agenda is written. A cancelled meetup's start turns red, with the reason on hover:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{DateStyle, IconColumn, IconSize, Table, TextColumn};
use halogen::{Color, Icon};

use crate::models::{Audience, Meetup, MeetupPolicy, Venue};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = Meetup::title)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((
            TextColumn::new(Meetup::title).sortable().searchable(),
            IconColumn::new(Meetup::online)
                .label("Where")
                .true_icon(Icon::Video)
                .false_icon(Icon::MapPin)
                .true_color(Color::Info)
                .false_color(Color::Gray),
            TextColumn::relationship(Meetup::venue, Venue::name).label("Venue").icon(Icon::MapPin),
            TextColumn::new(Meetup::starts_at)
                .date_time()
                .date_style(DateStyle::Full)
                .color_using(|meetup: &Meetup| meetup.cancelled_at.map(|_| Color::Danger))
                .icon_using(|meetup: &Meetup| meetup.cancelled_at.map(|_| Icon::CalendarX))
                .tooltip_using(|meetup: &Meetup| meetup.cancellation_reason.clone()),
            // Sponsors hold some seats, so a meetup fills up sooner than its capacity says.
            TextColumn::new(Meetup::capacity)
                .numeric(0)
                .placeholder("Unlimited")
                .color_using(|meetup: &Meetup| {
                    let capacity = meetup.capacity?;
                    match meetup.reserved_seats {
                        reserved if reserved >= capacity => Some(Color::Danger),
                        reserved if reserved * 2 >= capacity => Some(Color::Warning),
                        _ => None,
                    }
                })
                .description_using(|meetup: &Meetup| {
                    (meetup.capacity.is_some() && meetup.reserved_seats > 0)
                        .then(|| format!("{} for sponsors", meetup.reserved_seats))
                }),
            TextColumn::new(Meetup::languages).list().limit_list(2),
            IconColumn::exists(Meetup::agenda_items).label("Agenda"),
            IconColumn::list(Meetup::audiences)
                .icons([
                    (Audience::Beginners, Icon::Sprout),
                    (Audience::Experts, Icon::Award),
                    (Audience::Students, Icon::GraduationCap),
                    (Audience::Teams, Icon::Users),
                ])
                .size(IconSize::Small),
            TextColumn::new(Meetup::topics).bulleted().limit_list(2).expandable_limited_list(),
            TextColumn::new(Meetup::keywords).separator(",").badge().toggleable_hidden_by_default(),
        ))
    }
}
# fn main() {}
```

Each card of the venues list opens on the venue's stacked photos, as [Layouts of cards](#layouts-of-cards) shows.

## Color columns

`ColorColumn` shows a CSS color, such as `#2563eb`, as a small swatch beside the color's text in the panel's monospace font. A list of colors shows a swatch for each, over several lines with `wrap()`. `copyable()` adds a copy button, `sortable()` lets users sort by the column, and `searchable()` adds it to the search when it holds text.

Each section of The Forge has an accent color on the website. The categories list shows it on every row, and a designer copies it from there into the website's theme. A magazine has few sections, so the list holds all of them at once and the browser sorts and searches them (see [Client-side tables](#client-side-tables)):

```rust,standalone_crate
# use app::*;
use halogen::form::{ColorPicker, Form};
use halogen::table::{ColorColumn, Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(model = Category, policy = CategoryPolicy, record_title_attribute = Category::name)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((ColorPicker::new(Category::color),))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((
                TextColumn::new(Category::name).sortable().searchable(),
                ColorColumn::new(Category::color).label("Accent").copyable(),
                TextColumn::count(Category::posts).label("Posts").sortable(),
            ))
            .client_side()
    }
}
# fn main() {}
```

## Editable columns

Four columns draw a control in each cell that writes the record, so a user changes a value without opening the record:

- `ToggleColumn` writes a `bool` as its switch is flipped. `on_icon` and `off_icon` put an icon in the switch's thumb, and `on_color` and `off_color` color the switch, `Primary` when on and `Gray` when off unless set.
- `CheckboxColumn` writes a `bool` as its checkbox is checked or cleared.
- `SelectColumn` writes the option that the user chooses. `options` takes `(value, label)` pairs, as `[(1, "Low"), (2, "High")]`, shown in that order, and `enum_options()` takes the values of an enum that implements `HasOptions`, labelled by its labels. A value that the column can't hold, or one that two pairs share, stops the panel's boot.
- `TextInputColumn` writes text, a number, a `Decimal` or an IP address when the user leaves the input or presses Enter, if the text changed. Escape puts the record's value back. A number column asks for a number, and an empty input writes `NULL` on a nullable column.

A cell writes through the resource's form field of the same name, with `PATCH /admin/{resource}/{key}/columns/{column}`. The write is the edit page's save of that one field, so everything that guards the edit page guards the cell too:

- the policy's `update`, for the record;
- the field's rules, its `visible_to` and its `editable_by` (see [Who sees and changes a field](fields.md#who-sees-and-changes-a-field));
- the [hooks](resources.md#hooks) and the write events of a save;
- the record's [version](resources.md#stale-saves). The row carries the version that the list loaded, and a write over a change that someone made since then writes nothing.

The form must therefore have a field of the column's name that its edit page writes, or the panel refuses to boot and names the column. A [nested resource](resources.md#nested-resources) edits its records on their own pages, so an editable column in its table stops the boot as well.

The value that the user picks shows at once, while the write is under way, and a toast confirms the save, as "Comment saved" above the record's title. A write that fails rolls the cell back: a value that the field's rules refuse shows their error under the control, and a record that changed since the list loaded brings the toast "The comment changed since you opened it." and shows the record as it stands. `without_optimistic()` shows the value only once the server has saved it. A cell's write waits for the requests in flight, as every write in the panel does, so it never overtakes a save.

A select's options and an input's look have options of their own:

- `disable_option_when(|value| value == "spam")` shows the options for whose value the closure returns `true`, but keeps them from being chosen. The server refuses them too, with "The selected status is invalid.", as it refuses any value that isn't an option.
- A select on a nullable column offers to clear the choice, under its `placeholder`, or a dash without one. `without_selectable_placeholder()` keeps a choice from being cleared once it is made.
- `searchable_options()` lets the user filter a long list of options by typing.
- `email()` asks the browser for an email address, which the field's `email` rule checks, and `input_mode(InputMode::Tel)` shows the keyboard of that kind on a phone. `step(0.01)` sets the interval of a number input's arrows.
- `prefix` and `suffix` show text before and after the input, such as a currency's sign or a unit, which isn't part of the value. `prefix_icon`, `suffix_icon`, `prefix_icon_color` and `suffix_icon_color` do the same with icons.

Each control is named by the column's header for screen readers, and keeps its own clicks: an editable column never carries the row's link, and a click on its control never opens, selects or expands the row. The control shows its value disabled where the user can't write it: on a row whose record the policy's `update` refuses, in a [read-only table](#read-only-tables), and in the tables that other pages embed, a [table widget's](panel.md#widgets) and a [relation manager's](resources.md#relation-managers). [Testing](testing.md#writing-records) shows how a test writes a cell with `update_column`.

The Forge's moderators move a comment between pending, approved and spam right in its row of the moderation queue. The status's select writes through the form's own `Select`, so a moderator whom the policy lets update the comment changes it in either place, and the dashboard's "Pending comments" widget shows the same status without the control:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, Select, TextInput};
use halogen::table::{SelectColumn, Table, TextColumn};

use crate::models::{Comment, CommentPolicy};

#[halogen::resource(model = Comment, policy = CommentPolicy, record_title_attribute = Comment::author_name)]
impl CommentResource {
    fn form(form: Form<Comment>) -> Form<Comment> {
        form.components((
            TextInput::new(Comment::author_name).required(),
            Select::new(Comment::status).enum_options().required(),
        ))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table.columns((
            TextColumn::new(Comment::author_name).label("Author").searchable(),
            SelectColumn::new(Comment::status).enum_options().width("8rem"),
        ))
    }
}
# fn main() {}
```

The other three take a column of their type in the same way, here a post's:

```rust,standalone_crate
# use app::models::Post;
use halogen::table::{CheckboxColumn, TextInputColumn, ToggleColumn};
use halogen::{Color, Icon};

# fn columns() {
ToggleColumn::new(Post::featured).on_icon(Icon::Pin).on_color(Color::Warning);
CheckboxColumn::new(Post::comments_enabled).label("Comments open");
TextInputColumn::new(Post::reading_time).suffix("min").placeholder("Not counted");
# }
# fn main() {}
```

## Column groups and headers

`.column_group(ColumnGroup::new("Publishing", (..)))` adds its columns to the table, as `columns` does, under a heading of its label in a row above their headers. Screen readers take it as the heading of the columns below it. The Forge's posts list puts whether a post is published, when, and until when it stays online under "Publishing". The heading is centered unless `alignment(Alignment::Start)` or another side places it, and `wrap_header()` breaks a long one over several lines.

A group spans the columns of its own that stand side by side. A column that a user [hides](#the-viewers-layout) leaves its group, and a column that a user moves out of its group splits the heading in two. A group whose columns `visible_when` or `hidden()` all keep from a user is gone from that user's page. A column group arranges headers, while [grouping](#grouping) arranges records, which is a different feature.

`wrap_header()` works on any column's header too, for a header longer than every value below it. Where a tall cell stretches its row, the row's other cells center their content in the height. `vertical_alignment(VerticalAlignment::Start)` keeps a column's content at the top instead, level with the tall cell's first line. `grow()` gives one column the width that a table narrower than its page leaves over, rather than sharing that width among all the columns.

## The table's look

- `.heading("Pending comments")` gives the table a title, which is also its accessible name, and `.description(..)` adds a line of text under the title. A dashboard's [table widget](panel.md#widgets) heads its table with its own heading and description, as The Forge's "Pending comments" widget does.
- `.striped()` shades every other row, so the eye keeps to one row across a long table, as on the subscribers list. `.column_borders()` draws lines between the columns as well as the rows, as between the figures of the staff list.
- `.record_color(|comment: &Comment| ..)` tints a record's whole row, or its card, in the `Color` that the closure returns, and leaves it as it is for `None`. Like the [cells' closures](#cells-that-follow-their-record), the closure runs on the server for each row of the page, and its color travels with the row under its `$color` key. The row takes the color's subtle shade, on which its text and badges keep their contrast in light and dark mode. The moderation queue tints spam in the danger color, whichever tab shows it.

## Wide tables

A table too wide for its page scrolls sideways within its own frame, and the page itself never scrolls sideways. When the page scrolls down, the table's header stays in sight under the panel's top bar until the table ends, so a long list such as The Forge's subscribers keeps its column names in view. Columns with [`visible_from`](#options-of-every-column) leave the table as its frame narrows, before it has to scroll.

Three parts of a row hold still while the other columns slide sideways under them, with a shadow on whichever edge hides more of the table:

- first in the row, the selection's checkboxes, with the expand chevrons beside them when the rows [expand](#expanding-a-row);
- after the checkboxes and any columns that the viewer [pinned](#the-viewers-layout), the column that carries the row's link, usually the record's title (see [Opening a record](#opening-a-record)), except on a phone, where it would take the width that the others scroll through, so it scrolls with them;
- last in the row, the row actions, so they never scroll out of reach.

The row actions come after every column, where `RecordActionsPosition::AfterColumns`, the default, puts them. `.record_actions_position(RecordActionsPosition::BeforeColumns)` puts them between the checkboxes and the columns, and `RecordActionsPosition::BeforeCells` before everything, the checkboxes included. They hold still in each of these places. The moderation queue starts every row with its actions, so a moderator approves a comment or marks it as spam without reading across the row.

## Phones and cards

A row with every column would be several screens wide on a phone. Below the window's `sm` breakpoint, 40 rem, every record is therefore a card, as Filament's `stackedOnMobile()` makes it. Halogen makes this the rule for every table, since any list may be the one that someone works through on a phone: The Forge's moderators clear the comment queue from theirs, scrolling on through its [older comments](#infinite-scroll).

A card shows the few values that tell one record from the next, compact enough for a phone to show five to seven records at once. Each column of the table takes one of four places on it, or none:

| Method | Place on the card |
|---|---|
| `card_title()` | The heading, which holds the link to the record (see [Opening a record](#opening-a-record)), with the column's own `description` on one line under it |
| `card_badge()` | A badge at the card's end, beside the title, such as a post's stage |
| `card_description()` | A line of text under the title, cut to one line |
| `card_meta()` | A short value among the facts at the card's foot, each a label and its value, on a line that wraps |

Without any of these methods, the table places its columns itself. The column of the resource's `record_title_attribute`, or else the first text column that isn't a badge, titles the card; the first badge column is its badge; and the two columns that the table shows at first after the title, other than images, are its meta. Once any column of the table takes a place, the card shows the placed columns and no others, so the table says everything that its cards show, as in `TextColumn::new(Comment::author_name).card_title()` beside `TextColumn::new(Comment::body).card_description()`. A column without a place stays off the card, and the record's pages show it. The column that holds the record's link always shows: it titles a card that no column titles, and joins the meta otherwise. A column that the user hides in the [column manager](#the-viewers-layout) leaves the card as it leaves the row.

The checkbox leads the card, and the row actions end its first line, after the chevron of an [expanding](#expanding-a-row) row, all within reach without scrolling sideways. A card has no header to click, so the "Sort by" select of the list's View menu sorts the cards, as it sorts the rows, through every sortable column in both directions and the table's default order. In a [grouped](#grouping) list, each group's cards follow the group's title. The search, the filters, the tabs, the grouping, the selection bar and the pagination work above the cards as above the rows.

`.without_stacked_on_mobile()` keeps rows on phones, which then scroll sideways as on any screen (see [Wide tables](#wide-tables)).

### Layouts of cards

`.columns_layout((..))` adds its columns to the table as `columns` does, and makes every record a card at every width, arranged by these layouts in place of the card's four places:

- `Split::new((..))` sets its parts in a row, such as a venue's name beside its capacity, and `from(ContainerSize::Sm)` keeps that row once the card is that wide, 24 rem for `Sm`, and stacks the parts in a narrower card. Each card measures its own width, so a card in a grid of three splits as one alone on a phone does. Each part is as wide as its content, except the stacks, panels and columns that `grow()`, which share the width left over.
- `Stack::new((..))` sets its parts one above the other, lined up at the start, or at the edge that `alignment(Alignment::End)` names.
- `Panel::new((..))` sets its parts on a muted background below the rest of the card, for details that a reader looks up only when needed. `collapsible()` gives it a button that opens and closes it, and `collapsed()` starts it closed.

Layouts nest, each holding a tuple of up to 32 columns and layouts. A column inside a layout shows no label, though screen readers still read the label before the value. `.content_grid(..)` sets how many cards share a line by the list's width. It takes a `Columns`, as a form's [`columns`](fields.md#layouts) does: a bare `content_grid(3)` gives one card a line on a narrow list, two from the `md` container size and three from `2xl`, so that no card is narrower than 14 rem, while `Responsive::new(1).at(ContainerSize::Xl3, 2).at(ContainerSize::Xl5, 3)` names the steps itself. Without it, each card takes a whole line. The column manager still shows and hides the layout's columns, and the View menu still sorts by them.

Organizers choose venues by their photos, so The Forge lists them as a grid of cards. A card opens on the venue's stacked photos and sets the name and the city beside the capacity, or above it in a card narrower than 20 rem. It keeps the venue's place on the map in a closed panel, which an organizer opens when planning how to get there. There are a few dozen venues, which an organizer sorts and searches in the browser while planning (see [Client-side tables](#client-side-tables)):

```rust,standalone_crate
# use app::*;
use halogen::custom::CustomColumn;
use halogen::form::{FileVisibility, Form, TextInput};
use halogen::table::{ContainerSize, FontWeight, ImageColumn, Panel, Responsive, Split, Stack, Table, TextColumn};

use crate::admin::components::{LocationColumn, LocationProps};
use crate::models::{Venue, VenuePolicy};

#[halogen::resource(model = Venue, policy = VenuePolicy, record_title_attribute = Venue::name)]
impl VenueResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((TextInput::new(Venue::name).required(),))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table
            .columns_layout((
                ImageColumn::new(Venue::photos)
                    .decorative()
                    .disk("public")
                    .visibility(FileVisibility::Public)
                    .stacked()
                    .limit(3),
                Split::new((
                    Stack::new((
                        TextColumn::new(Venue::name)
                            .weight(FontWeight::SemiBold)
                            .sortable()
                            .searchable(),
                        TextColumn::new(Venue::city).sortable().searchable(),
                    )),
                    TextColumn::new(Venue::capacity).numeric(0).suffix(" seats").sortable(),
                ))
                .from(ContainerSize::Xs),
                Panel::new((LocationColumn::new(Venue::location, LocationProps { zoom: 15 }).label("Location"),))
                    .collapsed(),
            ))
            .content_grid(Responsive::new(1).at(ContainerSize::Xl3, 2).at(ContainerSize::Xl5, 3))
            .client_side()
    }
}
# fn main() {}
```

## Search

A list shows its search box as soon as it has something to search. A text column joins the search with its own `searchable()`, and the table's `.searchable((Post::id, Post::slug))` adds model columns of any type, whether the table shows them or not. A computed column has no database column of its own, so `searchable_by([Subscriber::first_name])` names the model columns that it is searched in, and another call adds columns of another type.

The search splits its input into words, and a record matches when every word, or every `"quoted phrase"`, is found in one of the searchable columns: "rust release" finds "Release notes for Rust". Each kind of column finds a word in its own way:

- A text column matches the text that contains the word, in the table's [search mode](#search-modes).
- A relationship's column matches the records whose related record contains the word. The list first reads the keys of the related records that contain it, up to 1,000 of them (`MAX_RELATED_MATCHES`), and keeps its records whose foreign key is one of those keys, which the foreign key's index finds. Past that many, or through a relation whose key isn't on the record, it keeps the records that have such a related record, through a subquery.
- Any other column matches a word that parses as its type and equals its value, so `42` finds post 42 through the key's own index, whatever else the search looks in.

`.split_search_terms(false)` searches for the input as one piece, which The Forge's moderators need when they paste a spam phrase as it was posted. The server reads at most the first 1,000 characters of a search, and takes an input of more than 50 words as one piece. [Markdown and HTML](#markdown-and-html) columns are searched in the text that the database holds.

The box's placeholder says where the search looks, as "Search Title or Author". `.search_placeholder("Search text, author, slug or ID")` replaces it with the table's own words: The Forge's editors look a post up by a phrase of its text, its writer, or the address or the ID that a link gives them, and the posts list's placeholder tells them it takes any of these. The box searches half a second after the user stops typing, or after the time that `.search_debounce(Duration::from_millis(250))` sets. `.search_on_blur()` searches only when the box loses the focus or the user presses Enter, for a search that is costly for the database.

A [client-side table](#client-side-tables) searches in the browser, by rules of its own.

### Case and accents

A search ignores case and accents: "pho" and "PHỞ" both find "Phở", and "huong" finds Trần Thị Hương's posts through the author column. Each database gets there in its own way:

- **PostgreSQL** uses its `unaccent` extension, which one of the application's migrations creates:

```rust,standalone_crate
use laravel::db::{Transaction, Driver};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.driver() == Driver::Postgres {
        tx.query("CREATE EXTENSION IF NOT EXISTS unaccent").statement().await?;
    }
    Ok(())
}
# fn main() {}
```

- **MySQL and MariaDB** use collations that ignore accents and case, `utf8mb4_0900_ai_ci` on MySQL and `utf8mb4_uca1400_ai_ci` on MariaDB.
- **SQLite** folds the case of ASCII letters alone, as its `LIKE` does, so "pho" finds "Pho" but neither "Phở" nor "PHỞ": laravel-rust has no way to fold Unicode text on a SQLite connection.

`without_search_folding()` makes a text column match its text exactly, accents and case as typed. The Forge's redirects list searches its old paths this way:

```rust,standalone_crate
# use app::models::Redirect;
use halogen::table::{Collation, TextColumn};

# fn columns() {
TextColumn::new(Redirect::from_path)
    .searchable()
    .without_search_folding()
    .sortable()
    .sort_collation(Collation::Binary);
# }
# fn main() {}
```

### Search modes

`.search_mode(SearchMode::..)` sets how the search finds its words in the text columns, and with it which index the database reads. In every mode, the relationship columns and the columns of other types match as [above](#search).

| `SearchMode` | A word matches | Suits |
|---|---|---|
| `Contains` | Text that contains it, through `LIKE`, which reads every row: the default | Tables of up to some hundred thousand records |
| `Trigram` | Text that contains it, through a trigram index on PostgreSQL | Large tables searched by part of a word, such as an address or a name |
| `FullText` | A word of the text, through a full-text index, the most relevant records first | Long text searched by its words, such as articles |
| `Engine` | A record that the model's search engine finds | Models that a search engine already indexes |

The panel refuses to boot when a [client-side table](#client-side-tables) or a table that [searches through a method](#searching-through-a-method) sets a mode other than `Contains`, since the mode would go unused.

**`Trigram`** matches on PostgreSQL through `immutable_unaccent(column)`, which is `unaccent` marked immutable, so that an index may call it where it can't call `unaccent` itself. A `gin_trgm_ops` index of the `pg_trgm` extension over the same expression then finds the rows that contain a word without reading every row. MySQL, MariaDB and SQLite have no trigram index, and match as `Contains` does. A column `without_search_folding()` matches its exact text, which an index of the folded text can't find, so it reads every row as in `Contains`.

The Forge's support staff find a reader among a million by part of their address or their name, through a migration like this one. PostgreSQL builds an index with no schema on its search path, so the function names `unaccent`'s schema:

```rust,standalone_crate
use laravel::db::{Transaction, Driver};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.driver() != Driver::Postgres {
        return Ok(());
    }
    for statement in [
        "CREATE EXTENSION IF NOT EXISTS pg_trgm",
        "CREATE OR REPLACE FUNCTION immutable_unaccent(text) RETURNS text \
         LANGUAGE sql IMMUTABLE PARALLEL SAFE STRICT \
         AS $$ SELECT public.unaccent('public.unaccent'::regdictionary, $1) $$",
        "CREATE INDEX subscribers_email_trigram ON subscribers \
         USING gin (immutable_unaccent(email) gin_trgm_ops)",
    ] {
        tx.query(statement).statement().await?;
    }
    Ok(())
}
# fn main() {}
```

**`FullText`** finds each word, or each quoted phrase, in a full-text index of the table's searchable text columns. The index matches a word's other forms as the language has them, so "releases" finds "Release notes". The words have to be in the index. The relationship columns and the other columns match as usual, and a record matches when either finds it: "linh tran" finds Linh Tran's posts by their author, and a post's ID finds the post. While the user hasn't picked a sort, the most relevant records come first, and a sort that the user picks orders them instead. A column's own box searches that column as `Contains` does. Each database reads its own index:

- **PostgreSQL** reads the search with `websearch_to_tsquery`, in the text search configuration that `.search_language("english_unaccent")` names, `english` unless set. Its index is the one that `full_text([..]).language(..)` creates in the same configuration over the table's searchable text columns, in the order in which the table names them. A configuration that maps the words through `unaccent` ignores accents.
- **MySQL and MariaDB** read it with `MATCH .. AGAINST` in boolean mode, against a `FULLTEXT` index over the same columns, in the same order. A word that InnoDB's index leaves out, a stop word or a word under three characters, isn't required. InnoDB's index holds committed rows alone, so a test that runs in a transaction that never commits finds no record through it.
- **SQLite** reads it in an FTS5 table named after the model's table, as `posts_fts`, whose `content` is the model's table and whose `content_rowid` is its key, kept in step with it by triggers. Its `unicode61` tokenizer with `remove_diacritics 2` ignores case and accents. A full-text table on SQLite never searches its text with `LIKE`.

Relevance is no column that a cursor can hold, so a full-text table that pages by cursor, or scrolls infinitely, stops the panel's boot. The posts list searches its articles in full, and finds a post by its writer, its address or its ID:

```rust,standalone_crate
# use app::models::Post;
use halogen::table::{SearchMode, Table};

# fn table(table: Table<Post>) -> Table<Post> {
table
    .searchable((Post::id, Post::slug, Post::excerpt, Post::content))
    .search_mode(SearchMode::FullText)
    .search_language("english_unaccent")
# }
# fn main() {}
```

Its index, on each database:

```rust,standalone_crate
use laravel::db::{Transaction, Driver};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let columns = ["title", "slug", "excerpt", "content"];
    match tx.driver() {
        Driver::Postgres => {
            for statement in [
                "CREATE TEXT SEARCH CONFIGURATION english_unaccent (COPY = english)",
                "ALTER TEXT SEARCH CONFIGURATION english_unaccent \
                 ALTER MAPPING FOR hword, hword_part, word WITH unaccent, english_stem",
            ] {
                tx.query(statement).statement().await?;
            }
            tx.schema()
                .alter("posts", |table| {
                    table.full_text(columns).language("english_unaccent");
                })
                .await
        }
        Driver::MySql | Driver::MariaDb => {
            tx.schema()
                .alter("posts", |table| {
                    table.full_text(columns);
                })
                .await
        }
        Driver::Sqlite => {
            for statement in [
                "CREATE VIRTUAL TABLE posts_fts USING fts5(title, slug, excerpt, content, content = 'posts', \
                 content_rowid = 'id', tokenize = 'unicode61 remove_diacritics 2')",
                "CREATE TRIGGER posts_fts_insert AFTER INSERT ON posts BEGIN \
                 INSERT INTO posts_fts (rowid, title, slug, excerpt, content) \
                 VALUES (new.id, new.title, new.slug, new.excerpt, new.content); END",
                "CREATE TRIGGER posts_fts_delete AFTER DELETE ON posts BEGIN \
                 INSERT INTO posts_fts (posts_fts, rowid, title, slug, excerpt, content) \
                 VALUES ('delete', old.id, old.title, old.slug, old.excerpt, old.content); END",
                "CREATE TRIGGER posts_fts_update AFTER UPDATE ON posts BEGIN \
                 INSERT INTO posts_fts (posts_fts, rowid, title, slug, excerpt, content) \
                 VALUES ('delete', old.id, old.title, old.slug, old.excerpt, old.content); \
                 INSERT INTO posts_fts (rowid, title, slug, excerpt, content) \
                 VALUES (new.id, new.title, new.slug, new.excerpt, new.content); END",
                "INSERT INTO posts_fts (posts_fts) VALUES ('rebuild')",
            ] {
                tx.query(statement).statement().await?;
            }
            Ok(())
        }
    }
}
# fn main() {}
```

**`Engine`** hands the search to the search engine of a model that laravel-rust's search sets up: a `#[model(searchable)]` model that implements `Searchable`. The list reads up to 1,000 of the keys that the engine finds (`MAX_ENGINE_RESULTS`), and keeps those that its own query keeps, within the resource's scope, the tab and the filters, in the list's sort. The engine therefore never shows a user a record that the list wouldn't. When the engine finds more, the list's total counts those first keys alone and reads as that many and more, and a line under the table asks the user to refine the search.

The mode comes with Halogen's `search` feature, which is off by default (see [Cargo features](installation.md#cargo-features)), beside laravel-rust's own `search` feature:

```toml
[dependencies]
halogen = { version = "0.1", features = ["search"] }
laravel-rust = { version = "0.3", features = ["database-postgres", "search"] }
```

The resource macro writes the engine's search only for a `table` that names `SearchMode::Engine` itself. Without the feature, such a resource doesn't compile, and the panel refuses to boot when the mode comes from anywhere else. The Forge keeps no search engine, so none of its lists searches this way.

### Searching one column

`searchable_individually()` gives a column a box of its own beside the list's, named after the column, as "Search Email". The box searches that column alone and goes into the URL as `search_columns[email]=..`. The server takes such a search only for a column that the user sees and that is searchable this way. The column stays in the list's search as well, unless `without_global_search()` keeps it to its own box. A column's box finds the text that contains its input, through the trigram index in a `Trigram` table.

The Forge's support staff look a reader up by the address in a bounce, or by the name a reader signs with, and never want either to find the other, so the subscribers list gives each its own box (see [Counting the records](#counting-the-records)).

### Searching through a method

`.search_using("full_text")` hands the list's search to the resource's method marked `#[search("full_text")]`, as `fn full_text(query: Builder<Post>, user: &User, search: &str) -> Builder<Post>`. It serves a search that no mode covers, such as one in a column's JSON or through a database function of the application's own. The method gets the whole search and adds its own conditions to the list's query.

The searchable columns play no part in it, and the placeholder names no column. The list shows its search box for the method even when no column is searchable, and the columns' own boxes go on searching their columns. The panel refuses to boot when the table names a method that the resource doesn't mark, when the resource marks one that the table doesn't name, and when the table sets a `search_mode` beside the method.

## Sorting

A click on a `sortable()` column's header sorts the list by that column, which the URL records as `sort=title`, or `sort=-title` when descending. Another click reverses the order. A shift-click adds the column as the sort's next level instead: `sort=stage,-published_at` sorts by stage, and the posts of each stage by their publication time, latest first. A list sorts by up to five levels, and the server keeps only the levels that the table allows. With several levels, each sorted header shows its level's number, and the first level's header tells screen readers how the list is sorted. The list's View button opens a menu whose "Sort by" select sorts by any sortable column in either direction, or by the default order, and stands in for the headers on [cards](#phones-and-cards). A sort of several levels shows there as a choice of its own.

`.default_sort(Comment::created_at, SortDirection::Desc)` sorts the list while the URL asks for no sort, shows the arrow in that column's header, and allows that sort even when the column isn't `sortable()`. `.default_sort_by([Sort::asc(Post::stage), Sort::desc(Post::published_at)])` sets a default of several levels, as the posts list follows the workflow's stages, the latest published first within each. A computed column has no database column to sort by, so `sortable_by([Subscriber::first_name, Subscriber::email])` names the model columns that sort it, one after another, and another call adds tie-breakers of another type.

Some orders are in no column. As a level of `default_sort_by`, `Sort::using("next_occurrence", SortDirection::Asc)` sorts through the resource's method marked `#[sort("next_occurrence")]`, which receives the query and the direction and adds orders of its own. The URL can then name it as a level, as `sort=-next_occurrence`. The panel refuses to boot when a sort names a method that the resource doesn't mark, or the resource marks one that no sort names. Organizers plan ahead, so the meetups list shows the coming meetups first, the soonest at the top, then the cancelled ones, then the past ones:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Sort, SortDirection, Table, TextColumn};
use laravel::db::{Builder, Direction, expr};
use laravel::time::Timestamp;

use crate::models::{Meetup, MeetupPolicy};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = Meetup::title)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table
            .columns((
                TextColumn::new(Meetup::title).sortable().searchable(),
                TextColumn::new(Meetup::starts_at).date_time().sortable(),
            ))
            .default_sort_by([Sort::using("next_occurrence", SortDirection::Asc)])
    }

    #[sort("next_occurrence")]
    fn next_occurrence(query: Builder<Meetup>, direction: Direction) -> Builder<Meetup> {
        query
            .order_by(expr(Meetup::starts_at.lt(Timestamp::now())).order(direction))
            .order_by(expr(Meetup::cancelled_at.is_not_null()).order(direction))
            .order_by(Meetup::starts_at.expr().order(direction))
    }
}
# fn main() {}
```

Every column that a sort uses, `sortable_by`'s and `default_sort_by`'s included, follows two rules on every database:

- Empty values come last, ascending and descending alike. A draft at The Forge has no publication date, so a sort by Published at puts the drafts after the published posts in both directions. `sort_nulls(Nulls::First)` puts them first instead, which the newsletter uses to list its unscheduled issues before the scheduled ones.
- Text sorts alphabetically, capitals and small letters together. PostgreSQL, MySQL and MariaDB use the database's collation, which follows the language on a UTF-8 database, and SQLite uses `NOCASE`, which folds ASCII letters alone. `sort_collation(Collation::Binary)` sorts a text column by code point instead, capitals first, as paths and codes want.

Every sort ends with the records' key, in the direction of its last level, so records that every level ranks equal keep one order from page to page. A table that pages [by cursor](#pages-without-a-count) compares its sort columns' stored values from one page to the next, so its text follows the database's own order.

## Grouping

`.groups([..])` lets the user group the list's records from the "Group by" select of the list's View menu. A grouped list shows each group's records together under a row that names the group, and the URL records the group as `group=stage`, or `group=-stage` from the highest value down. The server orders the records by the group first and by the sort after it, so the sort orders the records within each group. It takes `group` only when it names one of the table's groups. A page carries where its groups start and end, read together with its records, and a group that goes on past the end of a page goes on under its row again at the top of the next.

- `Group::new(Post::stage)` groups by a column's value, under the value as each group's title, with the records without a value under "None". `labels(Stage::options())` titles each group by its value's label instead, and orders the groups in the labels' order rather than by value, with any value without a label after them.
- `Group::date(Comment::created_at)` groups a timestamp, date or date-time column by its day in the [panel's time zone](panel.md#time-zones), and each group's row writes the day out in full in the viewer's locale. The list orders the records by the column itself, so the records of one day follow each other by their time, whatever the user's sort.
- `label("Received")` names the group in the "Group by" select, which otherwise names it after its column.
- `collapsible()` makes each group's row a button that hides the group's records and shows them again.
- `descending()` orders the groups from the highest value down when the user picks the group, as a queue shows its latest day first. The select offers every group in both orders.

`.default_group(Group::date(Comment::created_at).label("Received").descending())` groups the list while the URL names no group. An empty `group=`, which the select's "Not grouped" sends, lists the records ungrouped.

A table that pages by cursor, [infinite scroll](#infinite-scroll) included, orders by columns alone, the group's column first, and its cursor can't hold `NULL`. It groups only by a column that never holds `NULL`, titling each group by its value rather than by `labels`, and the panel refuses to boot with any other group, naming its column. A list that scrolls infinitely shows a group that runs from one page into the next under a single row. A [client-side table](#client-side-tables) doesn't group.

The editors' weekly plan at The Forge is the posts list grouped by stage, in the workflow's order from Pitch to Published, each stage's posts sorted by their publication time. An editor collapses each stage once it is done. The moderation queue under [Tabs](#tabs) goes through the comments one day at a time, grouped by the day they came in:

```rust,standalone_crate
# use app::models::{Post, Stage};
use halogen::HasOptions;
use halogen::table::{Group, Sort, Table};

# fn table(table: Table<Post>) -> Table<Post> {
table
    .groups([Group::new(Post::stage).labels(Stage::options()).collapsible()])
    .default_sort_by([Sort::asc(Post::stage), Sort::desc(Post::published_at)])
# }
# fn main() {}
```

## Tabs

`.tabs([..])` puts a row of tabs above the list. The URL names the open tab, as `?tab=pending`. When it names none, the first tab is open, or the one that `.default_tab("approved")` names, and a name that no tab has stops the panel's boot. `Tab::new("pending")` takes its label from its name, "Pending", until `label` gives it other words or a catalog key, and `icon` puts an icon before the label.

A tab keeps some of the records through three options, and a record has to meet every one that the tab sets:

- `filter(Comment::status, CommentStatus::Pending)` keeps the records whose column equals the value, or is `NULL` for a value of `None`.
- `constraint(Post::reviewer_id, Is::Null)` keeps the records whose column is as an `Is` says: `Null`, `NotNull`, `Above`, `AtLeast`, `Below` or `AtMost` a value, or `OneOf` several.
- `query("scheduled")` keeps the records that the resource's method marked `#[tab("scheduled")]` keeps, for a condition that no column holds, such as one on the time of the request. The panel refuses to boot when a tab names a method that the resource doesn't mark, or the resource marks one that no tab names.

`badge_count()` shows how many records the tab keeps, however the table pages, and `badge_color(Color::Warning)` colors that badge, which is gray without it. The counts load once the list is there, in one count query for each tab with a badge, so they never keep the list waiting.

On the posts list, the editors' queue is "Needs review": the posts in review that no editor has taken on, its count in warning. Beside it, "Scheduled" holds the posts whose publication time is still ahead, which the website publishes by itself:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Is, Tab, Table, TextColumn};
use halogen::{Color, Icon};
use laravel::db::Builder;
use laravel::time::Timestamp;

use crate::models::{Post, PostPolicy, Stage, User};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).searchable(),)).tabs([
            Tab::new("all"),
            Tab::new("needs_review")
                .label("Needs review")
                .icon(Icon::ScanEye)
                .filter(Post::stage, Stage::InReview)
                .constraint(Post::reviewer_id, Is::Null)
                .badge_count()
                .badge_color(Color::Warning),
            Tab::new("scheduled").icon(Icon::Clock).query("scheduled").badge_count(),
        ])
    }

    #[tab("scheduled")]
    fn scheduled(query: Builder<Post>, _user: &User) -> Builder<Post> {
        query.filter(Post::published_at.gt(Timestamp::now()))
    }
}
# fn main() {}
```

The Forge's moderation queue has a tab for each comment status, the pending comments counted in warning and the spam in danger. It goes through the comments one day at a time, grouped by the day they came in, the latest day and the latest comments first, and scrolls on to the older ones. Each row shows the comment with its reader's formatting, the reader's email under their name to unmask a spammer who posts under several names, and the comment's exact time on hover. The comment takes the width that the other columns leave. On a phone, each comment's [card](#phones-and-cards) leads with the reader, the comment under them, and the status, which the moderator changes there too, beside the time it arrived. A click on a row selects it for the bulk actions, the chevron unfolds the whole comment, the status changes in its row's [select](#editable-columns), and spam is tinted in danger. The same table sets the empty state, the polling and its pause, the selection's limit, the place of the row actions and the density, which other sections of this page describe:

```rust,standalone_crate
# use app::*;
use std::time::Duration;

use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, Select, TextInput};
use halogen::table::{
    Group, RecordActionsPosition, RecordClick, SelectColumn, SortDirection, Tab, Table, TableDensity, TextColumn,
};
use halogen::{Color, Icon};

use crate::models::{Comment, CommentPolicy, CommentStatus};

#[halogen::resource(model = Comment, policy = CommentPolicy, record_title_attribute = Comment::author_name)]
impl CommentResource {
    fn form(form: Form<Comment>) -> Form<Comment> {
        form.components((
            TextInput::new(Comment::author_name).required(),
            Select::new(Comment::status).enum_options().required(),
        ))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table
            .columns((
                TextColumn::new(Comment::author_name)
                    .label("Author")
                    .searchable()
                    .description_using(|comment: &Comment| comment.author_email.clone())
                    .card_title(),
                TextColumn::new(Comment::body)
                    .searchable()
                    .markdown()
                    .line_clamp(2)
                    .grow()
                    .card_description(),
                SelectColumn::new(Comment::status).enum_options().width("8rem").card_meta(),
                TextColumn::new(Comment::created_at)
                    .label("Received")
                    .since()
                    .date_time_tooltip()
                    .sortable()
                    .card_meta(),
            ))
            .record_actions_position(RecordActionsPosition::BeforeColumns)
            .tabs([
                Tab::new("pending")
                    .icon(Icon::Clock)
                    .filter(Comment::status, CommentStatus::Pending)
                    .badge_count()
                    .badge_color(Color::Warning),
                Tab::new("approved").icon(Icon::Check).filter(Comment::status, CommentStatus::Approved),
                Tab::new("spam")
                    .icon(Icon::ShieldX)
                    .filter(Comment::status, CommentStatus::Spam)
                    .badge_count()
                    .badge_color(Color::Danger),
            ])
            .default_sort(Comment::created_at, SortDirection::Desc)
            .default_group(Group::date(Comment::created_at).label("Received").descending())
            .empty_state_heading("No comments yet")
            .empty_state_description("Comments show here once a reader writes one.")
            .empty_state_icon(Icon::MessageSquare)
            .poll(Duration::from_secs(30))
            .with_polling_toggle()
            .split_search_terms(false)
            .infinite_scroll()
            .max_selectable_records(500)
            .record_click(RecordClick::Select)
            .record_color(|comment: &Comment| (comment.status == CommentStatus::Spam).then_some(Color::Danger))
            .expand(Infolist::new().components((TextEntry::new(Comment::body).label("Comment"),)))
            .expand_single()
            .density(TableDensity::Comfortable)
    }
}
# fn main() {}
```

## Pagination

A table pages by number unless it says otherwise, and reports how many records it holds. Users pick 10, 25, 50 or 100 rows a page, and `.paginated([25, 50, 100])` offers other sizes. A request for a size that the table doesn't offer gets the default size, which `.default_pagination_page_option(50)` sets, or else the first size offered. No page holds more records than a [selection](#selecting-records) may, 1,000 unless `max_selectable_records` sets fewer, and a larger size stops the panel's boot. `.all_pagination_page_option()` offers "All" after the sizes: a page of as many records as a selection may hold rather than of every record, so the page stays bounded and further pages follow past that many.

The pager offers the previous and the next page, a button for each page near the current one and for the first two and the last two, and an ellipsis for the pages that it leaves out. When it leaves some out, a "Go to page" field beside it goes to the page whose number the user types, on Enter. `.extreme_pagination_links()` adds links to the first and the last page at the pager's two ends, for a list of many pages. The table's footer lays itself out by its own width, on one row: a narrow one, such as a phone's or a relation manager's beside a form, shows the previous and the next page around the current page out of the total, and a wider one adds the range of records, the page sizes, the page buttons from the `5xl` container size and the field from `6xl`, as it has room for them.

`.without_pagination()` puts every record on one page, without page sizes, for a table that only ever holds a few records. That page also holds no more records than a selection may, and when more records match, previous and next page past them. A table on one page pages by no cursor, so `cursor_paginate()` or `infinite_scroll()` after `without_pagination()` stops the panel's boot.

How the list counts its records decides how it pages:

| The list | Pages |
|---|---|
| Up to some hundred thousand records, or one that users read to its end | By number, counted exactly: the default |
| Millions of records that users search and filter rather than read through | By number, up to a [`count_limit`](#counting-the-records) |
| Records that users read from the top, such as the latest, and seldom far | `simple_paginate()`, [without a count](#pages-without-a-count) |
| A feed that users page or scroll through deeply, in the order of its columns | `cursor_paginate()` or [`infinite_scroll()`](#infinite-scroll), without a count |

### Counting the records

A table that pages by number counts the records that its query matches, with a `count(*)` that runs at the same time as the page's own query. A page that the pager turns to carries the list's total in its URL, as `total=1250`, and the server takes it rather than counting again, so turning the pages of a long list costs one query each. It counts again when the page comes back shorter than the total says, as when records were deleted meanwhile, and for each of the last pages, below. The browser leaves the total out of the query that it [remembers](#introduction), so a list that the user comes back to counts afresh.

The last pages of a list that sorts by its columns alone come from its far end. When a page lies in the second half, the server reads the list in the reverse order, skips the records after the page rather than those before it, and puts the page's records back in the list's order, so the last page loads as fast as the first. The posts list's last page holds The Forge's oldest posts, which editors open to bring an old article up to date.

`.count_limit(10_000)` counts at most that many records, as `SELECT count(*) FROM (SELECT … LIMIT 10001)` on every database, which stops reading once the count passes the limit. Past it, the summary reads "Showing 1 to 50 of 10000+ results", the pager offers previous and next beside the current page's number, without the page buttons, the "Go to page" field or a last page, and the list doesn't offer to [select every matching record](#selecting-records). Below it, the count is exact, so a search or a filter that narrows the list shows its exact total and every page again. A table that pages without a count has nothing to limit, so `count_limit` beside `simple_paginate()`, `cursor_paginate()`, `infinite_scroll()` or `without_pagination()` stops the panel's boot, and so does a limit of 0.

The Forge's subscribers run to a million readers. Support finds them by part of an address or a name, and the team narrows them with filters and segments rather than reading through them, so the list counts its first 10,000 readers and no more. It links to its first page, and to its last once a search or a filter brings it under that count. Not every reader gives a last name, so the name column sorts by first name and then by the email address, which every reader has, and is searched in both names. Support has a [search box](#searching-one-column) for the address and another for the name, which trigram indexes answer (see [Search modes](#search-modes)). The rows are striped to keep the eye on one reader, and since staff search the list by readers' email addresses, it remembers no query and keeps no saved views:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{SearchMode, Table, TextColumn};

use crate::models::{Subscriber, SubscriberPolicy};

#[halogen::resource(model = Subscriber, policy = SubscriberPolicy, record_title_attribute = Subscriber::email)]
impl SubscriberResource {
    fn form(form: Form<Subscriber>) -> Form<Subscriber> {
        form.components((TextInput::new(Subscriber::email).email().required().unique(),))
    }

    fn table(table: Table<Subscriber>) -> Table<Subscriber> {
        table
            .columns((
                TextColumn::new(Subscriber::email).sortable().searchable_individually(),
                TextColumn::computed("name", |subscriber: &Subscriber| match &subscriber.last_name {
                    Some(last_name) => format!("{} {last_name}", subscriber.first_name),
                    None => subscriber.first_name.clone(),
                })
                .sortable_by([Subscriber::first_name, Subscriber::email])
                .searchable_by([Subscriber::first_name])
                .searchable_by([Subscriber::last_name])
                .searchable_individually(),
                TextColumn::new(Subscriber::created_at).label("Subscribed").date().sortable(),
            ))
            .striped()
            .search_mode(SearchMode::Trigram)
            .count_limit(10_000)
            .extreme_pagination_links()
            .paginated([25, 50, 100])
            .default_pagination_page_option(50)
            .without_query_persistence()
            .without_saved_views()
    }
}
# fn main() {}
```

### Pages without a count

Three modes page without counting the records at all:

- `.simple_paginate()` offers previous and next alone, and reads one record more than the page shows to know whether a next page exists. With `extreme_pagination_links`, it links to the first page only, as it knows of no last page.
- `.cursor_paginate()` offers previous and next alone too, but pages after a cursor rather than an offset, so a distant page loads as fast as the first. The Forge's talks page through their reviews this way, in the Reviews relation manager.
- `.infinite_scroll()` pages by cursor as well, and loads the next page when the end of the list comes into view (see [Infinite scroll](#infinite-scroll)).

A cursor holds the values of the sorted columns, which can't be `NULL`. A table that pages by cursor therefore sorts only by columns that never hold `NULL`, `sortable_by`'s and the default sort's included. It never sorts by a `count`, a `Sort::using` method or a [full-text search's](#search-modes) relevance, and it groups only by columns that never hold `NULL`, as [Grouping](#grouping) explains. Any other sort or group stops the panel's boot with an error that names it and its column. A list without a total doesn't offer to [select every matching record](#selecting-records).

### Infinite scroll

`.infinite_scroll()` shows no pager. When the end of the list's rows, or of its cards, comes into view, the page after the cursor loads, announced to screen readers as "Loading more", and its records join the ones above. The list's address doesn't change, so a reload or a link opens the first page again. A change of the search, a filter, the sort, the group or the tab starts over from the first page, and a [selection](#selecting-records) holds rows of every page loaded so far. A list that [polls](#empty-states-and-polling) refreshes while it shows its first page alone, and holds still once the user has scrolled further, where a refresh would take away the pages below. A table that another page embeds, such as a [relation manager's](resources.md#relation-managers) or a [table widget's](panel.md#widgets), pages with previous and next instead.

The moderation queue under [Tabs](#tabs) scrolls this way. Moderators read it from the latest comment down, often on a phone, and the older comments come in as they reach the last one.

## Client-side tables

`.client_side()` sends at once every record that the filters and the tab keep, as `without_pagination` does, and the browser sorts and searches them without asking the server. A click on a header, or a word in the search box or in a column's own box, reorders or narrows the rows straight away. The URL still records the sort and the searches, so a reload or a link opens the same rows. The filters and the tabs still go to the server, which sends every record that they keep.

The browser sorts text regardless of case and every other value by comparing it, which puts ISO 8601 dates and times in time order. It searches the values that the searchable columns hold for the input as one piece, regardless of case. Unlike the server's [search](#search), it neither splits the input into words nor ignores accents, so "pho" doesn't find "Phở".

The browser can't do everything that the server does, so the panel refuses to boot when a client-side table asks it for:

- a group;
- a sort through a `Sort::using` method, or through columns other than the column's own, as a computed column's `sortable_by` sorts;
- a search through `search_using`, in a [mode](#search-modes) other than `Contains`, or in a model column that no column of the table shows;
- pages by cursor, as `cursor_paginate` or `infinite_scroll` after it ask for;
- a `max_selectable_records` above the row cap, which is the 1,000 records that a client-side table sends at most.

Past the row cap, previous and next page past the other records, and the browser sorts and searches the page that it holds. The Forge's categories list (under [Color columns](#color-columns)) and its grid of venues (under [Layouts of cards](#layouts-of-cards)) are client-side: the magazine has a handful of sections and a few dozen venues, which editors and organizers sort and search often.

## Empty states and polling

A list without records shows an empty state, headed after the resource's plural label, as "No comments", with a New button for the users who may create. `.empty_state_heading(..)` gives it another heading, `.empty_state_description(..)` a sentence under the heading, and `.empty_state_icon(..)` its icon, and the moderation queue sets all three. A list that a search or a filter empties says instead that nothing matches, as "No comments match", and offers Reset.

`.empty_state_action::<SyncPartnerFeed>()` offers one of the list page's [header actions](actions.md#listing-a-resources-actions) beside the New button, to a user who may run it, as the way to fill the empty list: The Forge's empty posts list offers to sync the syndication partners' feed. The action has to be among the resource's `index_header_actions`, or the panel doesn't boot, and it runs just as it does from the header. `.empty_state::<C>(props)` draws the whole empty state with a component of the application's asset module, a [render hook's](plugins.md#render-hooks) `HookComponent` with its typed props. A list that a search or a filter empties still offers Reset.

`.poll(Duration::from_secs(30))` refreshes the list's records at that interval while the page is open, so moderators see the comments come in as they work. A refresh keeps the query and the selection, and waits while a write, such as a save or an action's run, is still under way. A list that [scrolls infinitely](#infinite-scroll) refreshes only while it shows its first page alone.

`.with_polling_toggle()` puts a pause button in the list's toolbar, "Pause live updates" to screen readers and in its tooltip, which stops the refreshes for the user who presses it and turns into "Resume live updates", which starts them again. The browser keeps the pause for each user and list, so a moderator who reads a long thread keeps the queue still on later visits as well, until they resume it. A toggle on a table that doesn't poll stops the panel's boot.

## Rows and selection

### Opening a record

From a record's row, a user who may edit the record reaches its edit page, and a user who may only view it reaches its View page. The row holds one link, around the value of the record's title column, the column of the resource's `record_title_attribute`. A screen reader therefore lists the rows' links by the records' titles alone, as "Release notes for Rust", without the description under them.

The link needs a column that shows at every width, has no button or control of its own, renders no HTML of its own and takes its row's clicks. A column with `copyable()`, `tooltip`, `action`, `without_click()`, `visible_from`, `markdown()` or `html()`, and an [editable column](#editable-columns), hands it on: to the first text column that can carry it, or else to the first column of any kind that can, or, when some width hides every such column, to the first column without a button of its own.

The rest of the row leads to the same page. A click anywhere in its cells follows the link, and a modifier key opens it in another tab or window as on any link. The cells' own buttons, links and controls keep their own clicks, and a click that ends a selection of the row's text leaves that text selected. The link stays out of the page's tab order, since the row takes the keyboard focus instead (see [The keyboard](#the-keyboard)). A card has no row to focus, so its link stays in the tab order.

A row starts fetching the page behind its link as soon as the mouse button goes down on it, so that page is often on its way before the click ends. A pointer that only passes over the rows fetches nothing. The row that the user chose is tinted at once and stays tinted while its page loads.

`.record_url(|post: &Post| ..)` sends each row to the URL that the closure gives it, relative or with the `http`, `https`, `mailto` or `tel` scheme. A row whose closure returns `None`, or a URL with another scheme, has no link, and a URL outside the panel loads as a full page. `.open_record_url_in_new_tab()` opens every row's URL in another tab, and `.without_record_url()` links no row at all, for a table whose users work through its row actions.

The list's New button, and its empty state's, draw the create page's empty form at once, from the resource's schema that the browser already holds. When the server answers, it adds what the browser couldn't know, such as the header's actions, and leaves alone whatever the user typed in the meantime. After a save, "Create & create another" opens an empty form for the next record, and `.without_create_another()` takes that button off the create page.

### What a click on a row does

`.record_click(..)` sets what a click on a row does, which is to follow its link unless the table sets otherwise:

| `RecordClick` | A click on a row |
|---|---|
| `Page` | Follows the row's link, as every table does unless it says otherwise. |
| `Select` | Selects the row, or clears its selection, where the row can be selected (see [Selecting records](#selecting-records)). The moderation queue selects this way, as moderators gather comments for a bulk action. |
| `Expand` | Shows the row's [expansion](#expanding-a-row), or hides it. |
| `Preview` | Opens the record's View page in a modal, for a user who may view the record. |

With `Select`, `Expand` or `Preview`, the rows have no link, so Edit or View can show inline among the row actions, as in a table `without_record_url`. Whatever the setting, a row leaves the same clicks alone: those on a cell's own buttons, links and controls, those on a column `without_click()` or an [editable column](#editable-columns), and those that end a selection of its text.

### Expanding a row

`.expand(Infolist::new().components((..)))` puts a chevron at the start of each row, or before the actions on each [card](#phones-and-cards), which unfolds the record under its row, laid out by that [infolist](entries.md), whose entries show the record's own columns. None of it loads until a row first expands: it comes as an optional prop of the list's page, which the `expand` parameter of the list's URL names, so the list never fetches what nobody opens. The server reads the record within the resource's query scope, for a user whom the resource's policy lets list it, and leaves out every entry that its `visible_to` or `visible` hides from that user. `.expand_single()` folds the expanded row away when another one expands, which is how the moderation queue unfolds one comment at a time. A [table widget](panel.md#widgets) and a [relation manager](resources.md#relation-managers) draw their tables without the expansion.

### The keyboard

The rows are a single stop in the page's tab order, which lands on the row that had the focus last. These keys move among them:

| Key | Does |
|---|---|
| ↑, ↓ | Moves to the previous or the next row. |
| Home, End | Moves to the first or the last row. |
| Enter | Follows the row's link, as a click does. |
| Space | Selects the row, or clears its selection. |
| `x` | Selects the row, or clears its selection, from anywhere inside it, its action buttons included. |

Home, End, Enter and Space act while the row itself has the focus. In a field, none of these keys does anything but type. As they act only while the focus is among the rows, they keep working for a user who has turned single-key shortcuts off. `?` opens the shortcut sheet, which lists them under "Rows of the table", beside the [key bindings](actions.md#key-bindings) of the row actions, which run on the focused row. The Forge's moderators clear the queue from the keyboard this way, approving the focused comment with `A`.

### Row actions

Every table lays out its rows' [actions](actions.md#record-actions) the same way. One action at most shows inline, and the others wait in a menu, in a column that holds still while the table scrolls sideways (see [Wide tables](#wide-tables)), or at the end of each card's first line. A place that one row leaves empty and another fills keeps its room on every row, so the actions line up down the table. The inline action shows its label once the table is `4xl` wide, 56 rem, and its icon alone in a narrower one, named by the label for screen readers and in a tooltip, unless the action's own [`labeled_from`](actions.md#triggers) says otherwise. [In a table's rows](actions.md#in-a-tables-rows) tells which action goes where.

### Selecting records

The list's toolbar holds, in one row, its search, its [toolbar actions](actions.md#listing-a-resources-actions) that run on no record, such as a [resource action](actions.md#resource-actions) or the export, its Filters button and its View button. Those actions run from there as from a page's header. Its [bulk actions](actions.md#bulk-actions) show only once the user selects rows.

The rows' checkboxes select them for the bulk actions, and a record has a checkbox only when at least one bulk action allows it. A selected row takes a tint of the panel's primary color, readable in light and dark mode, and tells assistive technology that it is selected. The header's checkbox selects or clears the whole page, and shows a minus while only part of the page is selected. A shift-click on a row's checkbox selects, or clears, every row between the last row clicked and this one, in the order they show, so a moderator sweeps up a wave of spam by ticking its first comment and shift-clicking its last. Ranges come from the checkboxes: in a table whose click selects a row, a shift-click on the row itself selects that row alone.

A selection is either the rows that the user ticked, on any pages, or every record that the list matches except the rows that the user has unticked since. A change of the search, a column search, a filter or the tab empties it. Once a row is selected, the [selection bar](actions.md#the-selection-bar) takes the toolbar's row, at the toolbar's height, so the rows stay where they are. It counts the selection, as "498 of 500 comments matching are selected." once two rows are unticked from every match, offers to extend the selection to every record that the list matches, holds the bulk actions as buttons while they fit and in a "More" menu beyond, and clears the selection with the cross at its end.

A bulk action runs on at most 1,000 records, or the number that `.max_selectable_records(500)` sets, and refuses a larger selection outright. The bar offers every matching record only when the list knows its exact total and that total fits under the limit. Neither a table that [pages without a count](#pages-without-a-count) nor one past its [count limit](#counting-the-records) knows it. A run sends such a selection as every match except the unticked rows, and the server resolves it against the list's search, column searches, filters and tab, within the resource's scope and under the same limit (see [Bulk actions](actions.md#bulk-actions)). `.select_current_page_only()` takes the offer away, so a selection holds the rows ticked page by page.

`.selectable()` gives the rows checkboxes on a table without bulk actions too, for the record actions that read the selection through [`access_selected_records`](actions.md#actions-that-read-the-selection). An editor at The Forge copies a post's category to the posts selected beside it this way.

## Read-only tables

`.read_only_when(PostPolicy::read_only)` makes the table read-only for each user whom that `#[policy]` method without a record allows, asked again on every request. Those users still read, search, filter, sort, group and page the list and open its records, but the table keeps all of its actions and writes from them:

- the row actions, the toolbar actions, the export among them, and the table's header actions;
- the checkboxes, since no bulk action is left for a selection;
- the `action` buttons of the columns, and the action of the empty state;
- the controls of the [editable columns](#editable-columns), which show their values disabled.

The server keeps the same rule, so a request made by hand that runs one of the list's actions, or writes one of its cells, for such a user gets a `403`. It refuses a bulk action every time, a record's action unless the header of the record's edit or View page offers it, and an action that runs on no record unless a page's header offers it. The record's own pages keep their actions, and the list page's header and New button follow their own authorization. The Forge's Viewers read the posts list this way, without buttons that would only refuse them.

## The viewer's layout

The list's View button opens a menu with the list's sort, its group, its [saved views](panel.md#saved-views) and the Columns button, which opens the column manager, where each user arranges the list for their own work, with no code in the resource. On a phone, the menu opens as a sheet from the bottom of the screen. Each column has a line in the manager with:

- a checkbox that shows or hides the column, enabled only for a `toggleable()` column;
- a number field for its width in pixels, from 48 to 960, which the user empties to let the column fit its content again;
- Pin, which keeps the column at the table's start, after the checkboxes and at the width it had when pinned, while the other columns scroll under it;
- up and down arrows that move it among the pinned columns, or among the others.

Compact and Comfortable, below the columns, set the rows' density. Each change waits in a draft until the user presses Apply, so the table keeps still between clicks, and "Reset layout" returns the draft to the table that the resource declares. Every control is a checkbox, a button or a number field, which a keyboard and a screen reader use as well as a pointer.

The Columns button shows only when a column is `toggleable()`, so a table whose columns always show, such as The Forge's categories list, has none. The manager drops down from the button, or opens as a modal with `.column_manager_layout(ColumnManagerLayout::Modal)`, which suits a table of many columns. `.column_manager_columns(2)` lists the columns in that many columns, from one to four. The rows are compact until the user picks otherwise, or comfortable with `.density(TableDensity::Comfortable)`, as the moderation queue starts them, for each comment's two lines and for tapping on a phone.

The browser keeps each user's layout per panel and resource, through reloads and later visits until the user logs out. The server sees it only when the user keeps it in a [saved view](panel.md#saved-views), which applies it along with the view's query. A column that a deploy removes or renames drops out of the kept layout, and out of every saved view's, and the rest of the layout stays. A browser that keeps nothing, as some private windows don't, shows the declared layout on every visit. Cards follow the layout as well: a column that the user hides leaves its place on the card.

The Forge's posts list shows what this is for: one editor pins the title to keep it in sight while reading across, hides the slug and widens the stage, and each admin keeps the columns they read most at the start.

## Tables from other sources

Not every table's rows come from a model. The crawl errors that a search engine's API reports, for instance, live in no table of the application's database. Rows like these are a struct that derives `halogen::Row`, which gives each field a typed key, an associated constant of the field's name, that the table's columns and filters take as their column, as `TextColumn::new(CrawlError::url)`. The field marked `#[row(key)]` tells the rows apart. The table is a `Table<CrawlError>`, which the same builders shape as any other table.

A `TableSource<U>` reads the rows for a user of type `U`. Its `records(&query, &user)` returns a `SourcePage`: the page's `rows`, in the query's order, and the `total` number of rows on every page when the source knows it. Without a total, the pagination offers a next page while this one is full. Three constants say what the source can do, and a source that sets none of them neither sorts, searches nor filters:

- `SORTABLE` names the fields that it sorts by. A source that sorts by any field, or that fills a table over pages, sorts by the row's key as well.
- `SEARCHABLE` says whether it searches its rows.
- `FILTERABLE` names the table's filters that it applies.

The `SourceQuery` that `records` reads holds what the table keeps of the list's query:

- `search`, trimmed, when the table searches;
- `sort`, the fields and directions to sort by in turn, which end with the row's key, so rows whose sorted values tie keep one order from page to page. A table over pages with no sort sorts by the key alone, and a table on one page with no sort asks for none;
- `filters`, the values of the table's filters by name;
- `page`, from 1, and `per_page`, one of the sizes that the table offers, with `offset()` giving how many rows the pages before it hold.

`source_problems::<User, S>(owner, &table)` lists what `table` claims that the source `S` can't do, each as a sentence that names the column or the filter: a sortable column that `SORTABLE` doesn't name; a `SORTABLE` without the row's key, for a table over pages or a source that sorts at all; a search without `SEARCHABLE`; and a filter that `FILTERABLE` doesn't name. A table that the source can fill has none:

```rust,standalone_crate
# use app::*;
use halogen::table::{SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn, source_problems};
use serde::Serialize;

use crate::models::User;

/// A crawl error that the search engine reports for one of the magazine's URLs.
#[derive(halogen::Row, Serialize, Clone)]
pub struct CrawlError {
    #[row(key)]
    pub url: String,
    pub clicks: i64,
}

/// The search engine's latest report of the website's crawl errors.
pub struct Report(Vec<CrawlError>);

impl TableSource<User> for Report {
    type Row = CrawlError;

    const SORTABLE: &'static [&'static str] = &["clicks", "url"];

    async fn records(&self, query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<CrawlError>> {
        let mut rows = self.0.clone();
        for &(field, direction) in query.sort.iter().rev() {
            rows.sort_by(|a, b| {
                let order = match field {
                    "clicks" => a.clicks.cmp(&b.clicks),
                    _ => a.url.cmp(&b.url),
                };
                if direction == SortDirection::Desc { order.reverse() } else { order }
            });
        }
        let total = rows.len() as u64;
        let rows = rows.into_iter().skip(query.offset() as usize).take(query.per_page as usize).collect();
        Ok(SourcePage { rows, total: Some(total) })
    }
}

/// The crawl errors, the most clicked first.
pub fn crawl_errors() -> Table<CrawlError> {
    Table::new()
        .columns((
            TextColumn::new(CrawlError::url).label("URL"),
            TextColumn::new(CrawlError::clicks).numeric(0).sortable(),
        ))
        .default_sort(CrawlError::clicks, SortDirection::Desc)
        .paginated([25, 50])
}

# fn main() {
assert!(source_problems::<User, Report>("The crawl errors", &crawl_errors()).is_empty());
# }
```

[Testing](testing.md#tables-from-other-sources) shows how a test reads a source's pages.
