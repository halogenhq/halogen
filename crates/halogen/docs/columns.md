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
- [Column groups and headers](#column-groups-and-headers)
- [Phones and cards](#phones-and-cards)
  - [Layouts of cards](#layouts-of-cards)
- [The table's look](#the-tables-look)
- [Search](#search)
- [Sorting](#sorting)
- [Pagination](#pagination)
- [Tabs](#tabs)
- [Empty states and polling](#empty-states-and-polling)
- [Wide tables](#wide-tables)
- [Rows and selection](#rows-and-selection)
  - [Opening a record](#opening-a-record)
  - [What a click on a row does](#what-a-click-on-a-row-does)
  - [Expanding a row](#expanding-a-row)
  - [The keyboard](#the-keyboard)
  - [Row actions](#row-actions)
  - [Selecting records](#selecting-records)
- [Read-only tables](#read-only-tables)
- [The viewer's layout](#the-viewers-layout)

## Introduction

A resource's `table` method returns the table of its list page: the columns, and around them the [filters](filters.md), the tabs, the search, the sort and the pagination. `columns` takes a tuple of up to 32 columns, which may be of different kinds, or an array or a `Vec` of columns of a single kind. Each further call adds its columns after the ones before, as do [`column_group`](#column-groups-and-headers) and [`columns_layout`](#layouts-of-cards).

Every column is bound to a typed column of the model, such as `Post::title`, never to a string. A formatting option exists only on the types that it suits: `date_time()` compiles on a timestamp or a date, `money("VND")` on a number, `bulleted()` on a list and `IconColumn::boolean()` on a `bool`, and on nothing else.

The list's query lives in its URL, as in `/admin/posts?search=rust&sort=-published_at&filter[stage][]=draft&page=2`, so a colleague can open the same filtered list from a bookmark or a shared link. The server reads from the URL only what the table declares, its searchable and sortable columns, its filters and its tabs, and ignores everything else.

For each user, the browser remembers the last query of every list. A list reached without a query, from the sidebar or after a save or a delete, gets that query back, while a list opened by its address, from a bookmark or a reload, shows what the address asks for. Whatever the browser keeps for a user is stored under their ID: the queries of their lists, the [layouts](#the-viewers-layout) of their tables, and the records they opened last. Nobody else who uses the same browser sees it, and logging out clears it all. `.without_query_persistence()` keeps no query for a list whose searches are private in themselves: staff search The Forge's subscriber list by readers' email addresses, so the browser forgets those searches once they leave the list.

While a search, a filter, a tab, a sort or another page loads, the rows on screen stay where they are, dimmed, until the next ones take their place. Once the records have stopped changing for half a second, the table tells screen readers what it holds through its pagination's summary, such as "Showing 1 to 10 of 12 results", so a search typed letter by letter is announced once. On a page of many rows, the first 20 paint at once and the rest right after them.

## Available columns

| Column | Shows | Options of its own |
|---|---|---|
| `TextColumn` | A column of any type | `sortable`, `searchable` (on text), `without_search_folding`, `sort_collation`, `description`, `limit`, `words`, `wrap`, `line_clamp`, `size`, `weight`, `font_family`, `copyable`, `badge`, `color`, `colors`, `labels`, `prefix`, `suffix`, `placeholder`, `default`, `icon`, `tooltip`, `action::<A>()`, `without_click`, and the [closures](#cells-that-follow-their-record) `description_using`, `tooltip_using`, `color_using` and `icon_using`; on text, `markdown`, `html` and `separator`; on a number, `numeric(0)`, `money("VND")`, `divide_by`, `locale` and `compact`; on a `Timestamp`, `civil::Date` or `civil::DateTime`, `date`, `date_time`, `time`, `since`, `date_style`, `time_style`, `timezone` and their tooltips; on a list such as `Json<Vec<String>>`, `list`, `bulleted`, `limit_list(2)` and `expandable_limited_list` |
| `TextColumn::relationship(Post::user, User::name)` | A column of the related record | Those of `TextColumn`; `sortable` only through a `#[belongs_to]` relation |
| `TextColumn::count(Post::comments)` | The number of related records | Those of `TextColumn` |
| `TextColumn::exists`, `sum(User::posts, Post::fee)`, `avg` | Whether there is any related record, as Yes or No, or the sum or the average of a column of the related records | Those of `TextColumn`, except `sortable` and `searchable` |
| `TextColumn::computed("name", \|subscriber: &Subscriber\| ..)` | A value that a closure computes from the record | Those of `TextColumn`, with `sortable_by([..])` in place of `sortable` and `searchable` |
| `IconColumn` | A column of any type, drawn as icons | `sortable`, `icons`, `colors`, `size`, `tooltip_using`, `color_using`, `icon_using`; on a `bool`, `boolean`, `true_icon`, `false_icon`, `true_color`, `false_color` |
| `IconColumn::list(Meetup::audiences)` | A list, drawn as an icon for each item | Those of `IconColumn` except `sortable`, and `wrap` |
| `IconColumn::exists(Meetup::agenda_items)` | Whether there is any related record, as a check or a cross | Those of a boolean `IconColumn`, except `sortable` |
| `ImageColumn` | The URL or path of an image, a list of them, or an `Option` of one | `alt` or `decorative`, one of which is required; `sortable`, `circular`, `square`, `image_height`, `image_width`, `image_size`, `default_url`, `disk`, `visibility`; on a list, `stacked`, `ring`, `overlap`, `limit` and `wrap` |
| `ColorColumn` | A CSS color, a list of them, or an `Option` of either, drawn as swatches | `sortable`, `searchable`, `copyable`; on a list, `wrap` |

Cells that none of these can draw take a [custom column](plugins.md#custom-fields-columns-and-entries). Its Rust type names the component and types its props, and your asset module draws the cells, either as a component of the panel's [renderer](renderers.md), a React component with `halogen-react`, or as a custom element, which needs no framework and runs under every renderer. The Forge's venues list links each venue's coordinates to the map through one.

## Options of every column

Every kind of column takes these options:

- `label` sets the header, which otherwise is the column's name in sentence case. It takes plain words, or a key of the application's [catalog](panel.md#languages) for a header in the user's language.
- `header_tooltip` adds a help button beside the header, named by its explanation. The explanation shows while the pointer rests on the button or the keyboard focuses it, and a press opens and closes it, so it reads on a touch screen too, where nothing hovers.
- `toggleable()` lets each user hide the column in the column manager, and `toggleable_hidden_by_default()` keeps it hidden until a user shows it (see [The viewer's layout](#the-viewers-layout)).
- `alignment(Alignment::Center)` aligns the cells, `width("8rem")` fixes the column's width, and `visible_from(Breakpoint::Md)` leaves the column out on screens narrower than that breakpoint.
- `wrap_header()` lets a long header run over several lines rather than widen its column, `vertical_alignment(VerticalAlignment::Start)` holds the cells' content at the top of a row that a longer cell makes taller, or at its `End`, rather than in its middle, and `grow()` gives the column the width that the other columns leave (see [Column groups and headers](#column-groups-and-headers)).
- `sort_nulls(Nulls::First)` puts the records without a value ahead of the others (see [Sorting](#sorting)).
- `visible_when(PostPolicy::view_fee)` shows the column only to the users whom a `#[policy]` method without a record allows, and `hidden()` hides it from everyone.

A column hidden from a user is gone from their page entirely: its values leave the records before they are sent, its [closures](#cells-that-follow-their-record) never run, and the user can neither search, sort nor filter their list by it. That is how The Forge keeps what the magazine pays its writers away from the writers.

## Text columns

A `TextColumn` shows its value as text, which its options shape. A `bool` reads Yes or No in the viewer's language, unless `labels` names its values, and the sections below say how dates, numbers, lists and rich text read.

`badge()` draws the value as a badge, gray until `color` or `colors` colors it, and `labels` shows a label in place of each value. `colors` and `labels` take pairs of a value of the column's own type and what to show for it, as the `icons` and `colors` of an `IconColumn` do, as in `(true, Color::Success)` on a `bool` column; of two pairs that name the same value, the later wins. `halogen::Color` is one of `Primary`, `Gray`, `Success`, `Warning`, `Danger` and `Info`, each of which follows the panel's [brand colors](panel.md#branding-and-theme).

An enum can supply all of these at once. `Stage::options()` returns the labels of an enum that implements `halogen::HasOptions`, and `Stage::colors()` and `Stage::icons()` the colors and the icons of an enum that derives `halogen::HasColor` or `HasIcon` (see [Choices](fields.md#choices)), so that a stage looks alike in the form, the list and the View page.

The other options shape the cell:

- `description(Post::excerpt)` shows another column of the record under the value, smaller and muted.
- `limit(60)` cuts a long text after that many characters, and `words(12)` after that many words, and either shows all of it on hover. `wrap()` lets the text run over several lines, and `line_clamp(2)` wraps it but stops after that many lines.
- `size(TextSize::ExtraSmall)` sets the size of the text, from `ExtraSmall` to `Large`, the table's own `Small` unless set. `weight(FontWeight::SemiBold)` sets its weight, from `Thin` to `Black`, and `font_family(FontFamily::Mono)` sets its font to the panel's `Sans`, `Serif` or `Mono`.
- `prefix` and `suffix` put text before and after the value, `icon` puts an icon in front of it, and `tooltip` explains each cell through a button around the value, on hover or on focus.
- `copyable()` adds a button that copies the value, with which The Forge's editors copy a tag's hashtag into a social post.
- `placeholder("Uncategorized")` fills an empty cell with muted text, while `default(0)` replaces an empty value with a value of the column's type, which the column then formats like any other.
- `action::<Approve>()` makes the value a button that runs one of the resource's [record actions](actions.md#record-actions) on its row, as a click on a pending comment's status approves it. The button shows only on the rows that offer the action and where it isn't disabled, and screen readers name it by the value and the action, as "Pending: Approve". An action that isn't among the resource's `record_actions` keeps the panel from booting.
- `without_click()` keeps a click on the column's cells from doing what a click on the row does (see [What a click on a row does](#what-a-click-on-a-row-does)), for a column whose text the user selects and copies.

The buttons of `tooltip`, `copyable()` and `action` belong to the cell, so a column with one of them, or with `without_click()`, never holds its row's link (see [Opening a record](#opening-a-record)).

### Dates and times

`date_time`, `date` and `time` format a timestamp in the viewer's locale and in the [panel's time zone](panel.md#time-zones), and `since` says how long ago the moment was or how far off it is, as in "3 days ago". Without one of these options, a timestamp shows as stored.

- `date_style(DateStyle::Full)` writes the date at another length, from `Short`, as in "3/4/26", to `Full`, as in "Wednesday, March 4, 2026", and `time_style` does the same for the time. The date is `Medium` and the time `Short` unless set.
- `date_tooltip()`, `date_time_tooltip()`, `time_tooltip()` and `since_tooltip()` show the moment in another form on hover or focus of the value: the exact time under a `since`, or how long ago it was under a `date_time`.
- `timezone("America/New_York")` shows a timestamp in that IANA zone rather than the panel's, for a moment that belongs to a place. A zone that the IANA database lacks fails the panel's boot.

A `civil::Date` or `civil::DateTime` is a calendar date or a wall time with no zone attached, so it reads the same wherever the viewer is, and `timezone` on one fails the panel's boot.

### Numbers

`numeric(2)` shows a number with that many decimal places, in the viewer's locale, and `money("VND")` shows it as an amount of an ISO 4217 currency, with the currency's own number of decimal places unless `numeric` sets another. A currency code that isn't three letters fails the panel's boot. Without one of these options, a number shows as stored.

- `divide_by(100)` divides the number before it shows, for an amount stored in cents. An export divides it the same way, and a divisor of 0 fails the panel's boot.
- `locale("vi-VN")` writes the number in that BCP 47 locale rather than the viewer's, for an amount that its readers know in one country's form. A locale that isn't a language tag fails the panel's boot.
- `compact()` writes the number in its short form, as in "1.2K" or "₫12M", where its size reads better than its digits.

A formatted number sits at the end of its cell.

### Lists

A list shows its items separated by commas, or one per line with `list()`, or one per line after a bullet with `bulleted()`. `limit_list(2)` shows that many items and counts the others, and `expandable_limited_list()` adds a button under the list that shows the rest of it and hides them again. `badge()` draws each item as a badge of its own.

`separator(",")` splits a text column at each separator into the items of a list, which then shows as any list does, for a column that stores its items in one string.

### Markdown and HTML

`markdown()` renders a text column as Markdown, and `html()` as HTML. The server turns the text into HTML and sanitizes it with the [rich editor's](fields.md#files-and-rich-content) allow-list before any page receives it, so a `<script>` or an `onerror` in a reader's text never reaches the browser, let alone runs. The text keeps its formatting, its emphasis, code and links, and `line_clamp` keeps a long one to a few lines. A rendered column never holds its row's link, since its HTML may hold links of its own.

The posts list is The Forge's widest table. It colors each post's stage, names its author and its category, pins the featured posts, groups the columns of a post's publication under one heading, and shows its fee to admins alone. Its rows can be selected for "Copy category to selected" (see [Selecting records](#selecting-records)), its column manager opens as a modal that lays the columns out side by side in two columns (see [The viewer's layout](#the-viewers-layout)), it is [read-only](#read-only-tables) for a Viewer, and an empty list offers to sync the syndication partners' feed (see [Empty states and polling](#empty-states-and-polling)):

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{
    Alignment, Breakpoint, ColumnGroup, ColumnManagerLayout, FontFamily, FontWeight, IconColumn, ImageColumn, Table,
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
                    .visible_from(Breakpoint::Md)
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

## Cells that follow their record

Four closures give each record's cell a look of its own, where a fixed option gives every cell the same one:

- `description_using(|comment: &Comment| comment.author_email.clone())` shows its text under the value, in place of `description`'s column;
- `tooltip_using` shows its text on hover or focus of the value, in place of `tooltip`'s;
- `color_using(|meetup: &Meetup| ..)` colors the value with its `Color`, in place of `color` and `colors`;
- `icon_using(|post: &Post| post.featured.then_some(Icon::Pin))` puts its `Icon` in front of the value, in place of `icon`'s.

A `TextColumn` takes all four, and an `IconColumn` takes `tooltip_using`, `color_using` and `icon_using`, which replace the icons and colors that it keys by value. Each closure returns an `Option`, and `None` leaves the cell to the column's fixed options.

The closures run on the server, against the full record, for each row of the page that the user sees, so they read columns that the table doesn't show, such as the reader's email under a comment's author, without sending those columns to the browser. They return typed colors and icons, never CSS classes, so the cells keep to the panel's design and its Content Security Policy. A record's results travel with its row, under the row's `$cells` key, and a cell that no closure changes sends nothing. The table's [`record_color`](#the-tables-look) colors a whole row the same way.

## Relationship columns

`TextColumn::relationship(Post::user, User::name)` follows a relation and shows a column of the related record, or nothing when the record has no related record. It can be searched through any relation, but sorted only through a `#[belongs_to]` relation, whose foreign key sits on the record itself; a sortable column through any other kind of relation keeps the panel from booting.

For a relation to many records, these constructors summarize the related records:

- `TextColumn::count(Post::comments)` counts them, and is the only summary that can be sorted.
- `TextColumn::exists` says whether there is at least one, as Yes or No in the viewer's language. `IconColumn::exists` says it with a check or a cross instead, which `true_icon`, `false_icon`, `true_color` and `false_color` change.
- `TextColumn::sum` adds up one of their columns, and shows 0 when there are none.
- `TextColumn::avg` takes the average of one of their columns, and stays empty when none of them has a value.

`exists`, `sum` and `avg` can be neither sorted nor searched. A page's related records, or their aggregates, load in one more query for all of the page's rows together, never in a query for each row. The Forge's staff list sums up each writer's work this way, with a tooltip under the Fees header that says what the sum covers, a long header that wraps over its short figures, and lines between the figures that are read across:

```rust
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

An `IconColumn` draws an icon for each value, chosen by `icons` and colored by `colors`; a value without an icon shows nothing. The icon is one of lucide's, such as `Icon::MapPin`, or one that the application's asset module registers and that the column names as `Icon::custom("forge-anvil")` (see [Icons](panel.md#icons)). `size(IconSize::Small)` sets the size of each icon, from `ExtraSmall`, 12 pixels, to `TwoExtraLarge`, 32 pixels, and `Large`, 20 pixels, unless set.

On a `bool` column, `boolean()` draws `true` as a check in the success color and `false` as a cross in the danger color, which screen readers name Yes and No in the viewer's language. `true_icon`, `false_icon`, `true_color` and `false_color` change either side, and setting any of them makes the column boolean. `IconColumn::exists` draws in the same way whether a record has any related record (see [Relationship columns](#relationship-columns)).

`IconColumn::list(Meetup::audiences)` draws an icon for each item of a list, with its icons and colors keyed by the items, side by side on one line, or over several with `wrap()`. Screen readers read each icon by its item, so a list of icons says what it holds.

An `ImageColumn` shows the image at the URL that its column holds or, with `disk`, at a path on that disk, such as the path where a `FileUpload` stored a file:

- The disk named `public` serves its files at their public URLs, and every other disk at signed URLs that last 30 minutes, issued only for the records that the user may view. `visibility` chooses between the two explicitly.
- An image column compiles only once it says what its images are for: `alt` gives the text that screen readers read in place of the image, and `decorative()` marks images that add nothing that the rest of the row doesn't already say.
- `image_height` sets the images' height in pixels, 40 unless set, and `image_width` their width, without which an image keeps its proportions. `image_size` sets both at once. `circular()` crops the images into circles and `square()` into squares, and `default_url` gives a fallback image to a record that has none.
- A list of images shows them side by side, on one line or over several with `wrap()`. `stacked()` overlaps them, each by 8 pixels or the number that `overlap` sets, with a ring of the page's background around each, 2 pixels wide or as `ring` sets, from 0 to 8, that sets it apart from the one under it. `limit(3)` shows the first few and counts the others.

A meetup's row says whether it takes place online or at a venue, how full it is, who it is for and whether its agenda is drafted yet, and a cancelled meetup's start shows in red, with the reason on hover:

```rust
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

A venue's card shows its photos, stacked, which [Layouts of cards](#layouts-of-cards) lays out.

## Color columns

A `ColorColumn` draws a CSS color, such as `#2563eb`, as a swatch beside its text in the panel's monospace font. A list of colors shows a swatch for each, on one line or over several with `wrap()`. `copyable()` adds a button that copies the color, and the column can be `sortable()`, and `searchable()` on text.

Each of The Forge's sections has an accent color on the website, which its row shows, and which a designer copies into the website's theme:

```rust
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
        table.columns((
            TextColumn::new(Category::name).sortable().searchable(),
            ColorColumn::new(Category::color).label("Accent").copyable(),
            TextColumn::count(Category::posts).label("Posts").sortable(),
        ))
    }
}
# fn main() {}
```

## Column groups and headers

`.column_group(ColumnGroup::new("Publishing", (..)))` adds its columns after the table's other columns, as `columns` does, and heads them with its label in a row above their own headers, which screen readers read as the heading of the columns under it. The Forge's posts list groups whether a post is published, when, and until when it stays up, under "Publishing". A group's heading is centered unless `alignment(Alignment::Start)` sets another side, and `wrap_header()` lets a long one run over several lines. A group spans its columns that show side by side, so a column that a user [hides](#the-viewers-layout) leaves it, and a user who moves a column away from its group splits the heading in two. A group whose columns are all hidden from a user, by `visible_when` or `hidden()`, is gone from their page.

A column's own header takes `wrap_header()` too, for a header longer than any of its cells. In a row that a long cell makes taller, the other cells hold their content in the middle, or at the top with `vertical_alignment(VerticalAlignment::Start)`, which keeps a short value level with the first line of a long one. `grow()` gives a column the width that the other columns leave, so that a table narrower than its page widens that column rather than every column.

## Phones and cards

On a phone, a row of every column would be several screens wide. Below the `sm` breakpoint, 640 pixels, a table shows each record as a card instead, as Filament's `stackedOnMobile()` does, which Halogen turns on for every table, since each list is one that someone works through on a phone: The Forge's moderators clear the comment queue from theirs.

A card leads with the record's title, which holds the record's link (see [Opening a record](#opening-a-record)), and lists the other columns that the user shows, each under its label. Its checkbox sits at its start, and its row actions, at its end, are within reach without a sideways scroll. A card has no header to sort by, so a select above the cards sorts the list by each sortable column, ascending or descending, and offers the default order when the table has no default sort. Everything else, the search, the filters, the tabs, the selection bar and the pagination, works as it does above the cards.

`.without_stacked_on_mobile()` keeps the rows on a phone, where they scroll sideways, as they do at every width (see [Wide tables](#wide-tables)).

### Layouts of cards

`.columns_layout((..))` adds its columns to the table, as `columns` does, and lays each record out as a card of those columns at every width, arranged by these layouts:

- `Split::new((..))` puts its parts side by side, as a venue's photos beside its name, and `from(Breakpoint::Md)` only from that breakpoint up, with the parts one above the other below it. Each part takes the width of its content, except a stack, a panel or a column that `grow()`s, which share the width that the others leave.
- `Stack::new((..))` puts its parts one above the other, aligned at their start unless `alignment(Alignment::End)` sets another side.
- `Panel::new((..))` puts its parts on a muted surface of their own, under the card's other parts, for details that a reader opens when they need them. `collapsible()` adds a button that shows and hides the panel, and `collapsed()` starts it hidden.

The layouts nest, and each takes a tuple of up to 32 columns and layouts. A column in a layout shows its value without its label, which screen readers still read before the value. `.content_grid(Breakpoints { md: Some(2), xl: Some(3), ..Breakpoints::default() })` sets the cards side by side, that many from each breakpoint up, and one card fills each line without it. The column manager still shows and hides the layout's columns, and the select above the cards sorts them.

The Forge's venues are places with photos, so their list is a grid of cards: the photos stacked at the top, the venue's name and city beside its capacity, or above it on a phone, and its location on the map behind a button, which an organizer opens when they plan the way there:

```rust
# use app::*;
use halogen::custom::CustomColumn;
use halogen::form::{FileVisibility, Form, TextInput};
use halogen::table::{Breakpoint, Breakpoints, FontWeight, ImageColumn, Panel, Split, Stack, Table, TextColumn};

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
                .from(Breakpoint::Sm),
                Panel::new((LocationColumn::new(Venue::location, LocationProps { zoom: 15 }).label("Location"),))
                    .collapsed(),
            ))
            .content_grid(Breakpoints {
                md: Some(2),
                xl: Some(3),
                ..Breakpoints::default()
            })
    }
}
# fn main() {}
```

## The table's look

- `.heading("Pending comments")` puts a heading above the table, which also names the table for screen readers, and `.description(..)` a line under it. A dashboard's [table widget](panel.md#widgets) heads its table with the widget's own heading and description, as The Forge's "Pending comments" does on the dashboard.
- `.striped()` tints every other row, which helps the eye follow a row across a long table, as on the subscriber list, and `.column_borders()` parts the columns with lines, as the rows are, as on the staff list's figures.
- `.record_color(|comment: &Comment| ..)` tints a record's whole row, or its card, with the `Color` that the closure returns, and leaves it alone for `None`. The closure runs on the server for each row of the page, as the [cells' closures](#cells-that-follow-their-record) do, and its color travels with the row, under its `$color` key. A row takes the color's subtle shade, on which its text and badges keep their contrast in light and dark mode alike. The moderation queue tints spam in the danger color, wherever a tab shows it.

## Search

A list gets a search box once one of its columns is searchable, and has none until then. A text column becomes searchable through its own `searchable()`, and the table's `.searchable((Post::id, Post::slug))` adds columns of any type to the search, whether the table shows them or not. A text column matches the words that it contains, and any other column a word that parses as the column's type and equals its value, so `42` finds the post whose ID is 42.

The search splits what the user types into words, and a record matches when every word, or every `"quoted phrase"`, appears in one of the searchable columns: "rust release" finds "Release notes for Rust". `.split_search_terms(false)` searches for the whole text at once, which suits The Forge's moderators, who paste in an exact phrase of spam. The server keeps the first 1,000 characters of a search, and searches for a text of more than 50 words as a whole. A [Markdown or HTML](#markdown-and-html) column is searched in the text as stored.

A search ignores case and accents: "pho" and "PHỞ" both find "Phở", and "huong" finds the posts of Trần Thị Hương through the author column. Each database gets there in its own way:

- **PostgreSQL** relies on the `unaccent` extension, which one of the application's migrations creates:

```rust
use laravel::db::{AnyTransaction, Driver};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if tx.driver() == Driver::Postgres {
        tx.query("CREATE EXTENSION IF NOT EXISTS unaccent").statement().await?;
    }
    Ok(())
}
# fn main() {}
```

- **MySQL and MariaDB** compare through a collation that ignores accents and case alike: `utf8mb4_0900_ai_ci` on MySQL, and `utf8mb4_uca1400_ai_ci` on MariaDB.
- **SQLite** folds the case of ASCII letters alone, as its `LIKE` does, so "pho" finds "Pho" but neither "Phở" nor "PHỞ": laravel-rust has no way to fold Unicode text on SQLite's connections.

`without_search_folding()` has a text column match exactly, with case and accents. The Forge's old links are paths, which their list searches that way:

```rust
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

## Sorting

A click on the header of a `sortable()` column sorts the list by that column, which the URL records as `sort=title`, or `sort=-title` for the descending order; on a phone, the select above the [cards](#phones-and-cards) does the same. `.default_sort(Comment::created_at, SortDirection::Desc)` sorts a list whose URL asks for no sort, with the arrow in that column's header, and allows that sort whether the column is `sortable()` or not. A computed column has no database column behind it, so `sortable_by([Subscriber::first_name, Subscriber::email])` names the model's columns that it sorts by, one after the other; a second call adds tie-breakers of another type.

Two rules hold on every database for each column that a sort orders by, those of `sortable_by` and `default_sort` included:

- The records without a value come last, in either direction. The Forge's drafts have no publication date, so they follow the published posts however the list sorts by Published at. `sort_nulls(Nulls::First)` brings them to the top instead, as the newsletter does to put its unscheduled issues ahead of the scheduled ones.
- Text sorts alphabetically, with upper and lower case together. PostgreSQL, MySQL and MariaDB sort by the database's collation, which follows the language for a UTF-8 database, and SQLite by `NOCASE`, which folds ASCII letters alone. `sort_collation(Collation::Binary)` sorts a text column by code point, upper case first, as paths and codes need.

A cursor-paginated table compares the stored values of the columns that it sorts by, so its text keeps the database's own order.

## Pagination

A table pages by number by default, and shows how many records it holds. Users choose 10, 25, 50 or 100 rows a page. `.paginated([25, 50, 100])` sets the sizes on offer, and a request for any other size gets the default size, which `.default_pagination_page_option(50)` sets and which is otherwise the first size on offer. A page holds 100 rows at most.

Counting the records of a large table is slow, and two modes skip it:

- `.simple_paginate()` offers previous and next alone, and fetches one record more than the page shows to learn whether another page follows.
- `.cursor_paginate()` offers previous and next alone too, and pages after a cursor rather than an offset, so deep pages stay fast. A cursor holds the values of the sorted columns, which can't be `NULL`, so a cursor-paginated table sorts only by columns that never hold `NULL`, those of `sortable_by` and `default_sort` included, and never by a `count`. Any other sort keeps the panel from booting, with an error that names the sort and the column.

The Forge's subscriber list is long, so it pages after a cursor. Some readers give no last name, so the name column sorts by first name and then by email address, which every reader has. Its rows are striped, which keeps the eye on one reader across the row, and the list keeps no query, since staff search it by readers' addresses:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Subscriber, SubscriberPolicy};

#[halogen::resource(model = Subscriber, policy = SubscriberPolicy, record_title_attribute = Subscriber::email)]
impl SubscriberResource {
    fn form(form: Form<Subscriber>) -> Form<Subscriber> {
        form.components((TextInput::new(Subscriber::email).email().required().unique(),))
    }

    fn table(table: Table<Subscriber>) -> Table<Subscriber> {
        table
            .columns((
                TextColumn::new(Subscriber::email).sortable().searchable(),
                TextColumn::computed("name", |subscriber: &Subscriber| match &subscriber.last_name {
                    Some(last_name) => format!("{} {last_name}", subscriber.first_name),
                    None => subscriber.first_name.clone(),
                })
                .sortable_by([Subscriber::first_name, Subscriber::email]),
                TextColumn::new(Subscriber::created_at).label("Subscribed").date().sortable(),
            ))
            .searchable((Subscriber::first_name, Subscriber::last_name))
            .striped()
            .cursor_paginate()
            .select_current_page_only()
            .paginated([25, 50, 100])
            .default_pagination_page_option(50)
            .without_query_persistence()
    }
}
# fn main() {}
```

## Tabs

`.tabs([..])` puts tabs above the list. The URL names the open tab, as in `?tab=pending`, and the first tab is open when it names none. `Tab::new("pending")` takes its label, "Pending", from its name, unless `label` gives other words or a catalog key, and `icon` puts an icon in front of the label.

`filter(Comment::status, CommentStatus::Pending)` keeps the records whose column equals the value, or is `NULL` when the value is `None`. Each further `filter` narrows the tab, so a record has to match all of them. `badge_count()` shows how many records the tab holds, which only a table that pages by number counts.

The Forge's moderation queue has a tab for each status of a comment, and lists the latest comments first. Each row reads the comment as its reader formatted it, with the reader's email under their name, which tells a regular from a spammer who changes names, and the exact time of the comment on hover. The comment takes the room that the other columns leave, with its status and time level with its first line. A click on a row selects it for the bulk actions, its chevron opens the whole comment under it, a click on a pending comment's status approves it, and spam reads in danger. The same table sets the empty state, the polling, the selection, the position of the row actions and the density that the following sections describe:

```rust
# use app::*;
use std::time::Duration;

use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{
    RecordActionsPosition, RecordClick, SortDirection, Tab, Table, TableDensity, TextColumn, VerticalAlignment,
};
use halogen::{Color, HasOptions, Icon};

use crate::admin::actions::Approve;
use crate::models::{Comment, CommentPolicy, CommentStatus};

#[halogen::resource(model = Comment, policy = CommentPolicy, record_title_attribute = Comment::author_name)]
impl CommentResource {
    fn form(form: Form<Comment>) -> Form<Comment> {
        form.components((TextInput::new(Comment::author_name).required(),))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table
            .columns((
                TextColumn::new(Comment::author_name)
                    .label("Author")
                    .searchable()
                    .description_using(|comment: &Comment| comment.author_email.clone()),
                TextColumn::new(Comment::body).searchable().markdown().line_clamp(2).grow(),
                TextColumn::new(Comment::status)
                    .badge()
                    .labels(CommentStatus::options())
                    .colors([
                        (CommentStatus::Approved, Color::Success),
                        (CommentStatus::Spam, Color::Danger),
                    ])
                    .action::<Approve>()
                    .vertical_alignment(VerticalAlignment::Start),
                TextColumn::new(Comment::created_at)
                    .label("Received")
                    .since()
                    .date_time_tooltip()
                    .sortable()
                    .vertical_alignment(VerticalAlignment::Start),
            ))
            .record_actions_position(RecordActionsPosition::BeforeColumns)
            .tabs([
                Tab::new("pending")
                    .icon(Icon::Clock)
                    .filter(Comment::status, CommentStatus::Pending)
                    .badge_count(),
                Tab::new("approved").icon(Icon::Check).filter(Comment::status, CommentStatus::Approved),
                Tab::new("spam")
                    .icon(Icon::ShieldX)
                    .filter(Comment::status, CommentStatus::Spam)
                    .badge_count(),
            ])
            .default_sort(Comment::created_at, SortDirection::Desc)
            .empty_state_heading("No comments yet")
            .empty_state_description("Comments show here once a reader writes one.")
            .empty_state_icon(Icon::MessageSquare)
            .poll(Duration::from_secs(30))
            .split_search_terms(false)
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

## Empty states and polling

A list without any record shows an empty state, headed by the resource's plural label, as in "No comments", with a New button for a user who may create a record. `.empty_state_heading(..)` replaces the heading, `.empty_state_description(..)` adds a line under it, and `.empty_state_icon(..)` sets its icon, as the moderation queue does. When a search or a filter is what empties the list, the table says that no records match instead, as in "No comments match", and offers Reset.

`.empty_state_action::<SyncPartnerFeed>()` offers one of the list page's [header actions](actions.md#listing-a-resources-actions) beside the New button, where the user may run it, for the way to fill an empty list: an empty posts list offers to sync the syndication partners' feed. The action has to be among the resource's `index_header_actions`, or the panel doesn't boot, and it runs as it does from the header. `.empty_state::<C>(props)` shows a component of your asset module, a [render hook's](plugins.md#render-hooks) `HookComponent` with its typed props, in place of the whole empty state, while a search or a filter that empties the list still offers Reset.

`.poll(Duration::from_secs(30))` reloads the list's records at that interval for as long as the page stays open, so incoming comments reach the moderators as they work. A reload keeps the query and the selection, and the polling pauses while a write, such as a save or an action's run, is in flight.

## Wide tables

A table wider than its page scrolls sideways inside its frame, and the page itself never does. While the page scrolls down, the table's header stays in view, just under the panel's top bar, until the table ends, so a long list such as The Forge's subscribers keeps its column names in sight.

Three columns stay in place while the others scroll sideways under them, with a shadow at each edge that has more to show:

- the selection's checkboxes, and the chevrons of a table whose rows [expand](#expanding-a-row), at the start;
- the column that holds the row's link, usually the record's title (see [Opening a record](#opening-a-record)), after the checkboxes and any column that the viewer [pins](#the-viewers-layout);
- the row actions, at the end, so that they are always within reach.

The row actions come after every other column by default. `.record_actions_position(RecordActionsPosition::BeforeColumns)` moves them between the checkboxes and the other columns, and `RecordActionsPosition::BeforeCells` before every column, the checkboxes included. They stay in place wherever they are. The moderation queue leads each row with its actions, so moderators approve or mark a comment without reading across the row.

On a phone, the table shows [cards](#phones-and-cards) instead, unless it keeps its rows with `without_stacked_on_mobile()`. Its rows then scroll sideways as they do on a wider screen, with the title scrolling along, so that the other columns keep room to show.

## Rows and selection

### Opening a record

A row opens its record's edit page, or its View page for a user who may only view the record. Each row holds a single link, around the value of the record's title column, the column of the resource's `record_title_attribute`, so a screen reader lists each row's link by the record's title alone, as "Release notes for Rust", without the description under it. The link needs a column that shows on every screen, has no button of its own, renders no HTML of its own and takes its row's clicks, so a column with `copyable()`, `tooltip`, `action`, `without_click()`, `visible_from`, `markdown()` or `html()` passes it on. When the title column can't hold it, the link goes in the first text column that can, or else the first column of any kind that can, or, when every column drops out on some screen, the first column without a button of its own.

The rest of the row leads to the same page. A click anywhere else in the row's cells follows the link, with the modifier keys that open it in a tab or a window of its own, while the cell's own buttons and links keep their clicks, and a click that ends a selection of the row's text leaves the text selected. The link stays out of the page's tab order, since the row itself takes the keyboard focus (see [The keyboard](#the-keyboard)); a card has no row to take it, so its link is in the tab order.

The row starts fetching the page behind its link as soon as the mouse button goes down on it, so the page is often on its way before the click completes, while a pointer that merely sweeps across the rows fetches nothing. The chosen row is tinted at once, and stays tinted while its page loads.

`.record_url(|post: &Post| ..)` points each row at a URL of your own, either relative or with the `http`, `https`, `mailto` or `tel` scheme. A row whose URL is `None`, or has any other scheme, is no link, and a URL outside the panel opens with a full page load. `.open_record_url_in_new_tab()` opens every row's URL in a new tab. `.without_record_url()` leaves every row without a link, for a table whose users work through the row actions.

The list's New button, and the one in its empty state, paint the create page's empty form at once, from the resource's schema that the browser already holds. When the server answers, it adds the rest, such as the header's actions, and leaves whatever the user has typed in the meantime alone. The create page offers "Create & create another", which saves and opens a blank form, unless the table sets `.without_create_another()`.

### What a click on a row does

A click on a row follows its link, as `RecordClick::Page` says, unless `.record_click(..)` gives the click another job:

| `RecordClick` | A click on a row |
|---|---|
| `Page` | Follows the row's link, as every table does unless it says otherwise. |
| `Select` | Selects the row, or clears its selection, where the row can be selected (see [Selecting records](#selecting-records)). The moderation queue selects this way, as moderators gather comments for a bulk action. |
| `Expand` | Shows the row's [expansion](#expanding-a-row), or hides it. |
| `Preview` | Opens the record's View page in a modal, for a user who may view the record. |

Under any of the last three, the rows hold no link, so Edit or View may show inline among the row actions, as they do in a table `without_record_url`. The clicks that a row leaves alone are the same as under `Page`: those on a cell's own buttons and links, those on a column `without_click()`, and those that end a selection of the row's text.

### Expanding a row

`.expand(Infolist::new().components((..)))` gives each row a chevron at its start, which shows the record under its row as that [infolist](entries.md) lays it out, or at the end of its card on a phone. The expansion's entries load as the row first expands, as an optional prop of the list's page that the list's URL names with `expand`, so a list never loads what nobody opens. The server reads the record within the resource's query scope, for a user whom the resource's policy lets list it. `.expand_single()` keeps one row expanded at a time, and the moderation queue opens each comment in full under its row that way. A [table widget](panel.md#widgets) and a [relation manager](resources.md#relation-managers) show the table without its expansion.

### The keyboard

The rows take one stop in the page's tab order, on the row that last had the focus, and the keyboard moves among them:

| Key | Does |
|---|---|
| ↑, ↓ | Moves to the previous or the next row. |
| Home, End | Moves to the first or the last row. |
| Enter | Follows the row's link, as a click does. |
| Space | Selects the row, or clears its selection. |
| `x` | Selects the row, or clears its selection, from anywhere inside it, its action buttons included. |

Home, End, Enter and Space work while the row itself has the focus. None of these keys acts inside a field, where they are left to typing, and since they act only while the focus is in the rows, they stay on even for a user who turns single-key shortcuts off. The shortcut sheet that `?` opens lists them under "Rows of the table", next to the row actions' own [key bindings](actions.md#key-bindings), which run on the focused row. The Forge's moderators work through the queue this way, approving the focused comment with `A`.

### Row actions

Every table lays out its rows' [actions](actions.md#record-actions) alike: one action inline at most, and the others in a menu, in a column that stays in view as the table scrolls sideways (see [Wide tables](#wide-tables)), or at the end of each card on a phone. When one row leaves a slot empty that another row fills, the empty slot keeps its room, so the actions line up from row to row. [In a table's rows](actions.md#in-a-tables-rows) explains which action goes where.

### Selecting records

The table's [toolbar actions](actions.md#listing-a-resources-actions) sit in the toolbar above it. From there, an action that runs on no record, such as a [resource action](actions.md#resource-actions) or the export, runs as it would from a page's header, while a [bulk action](actions.md#bulk-actions) stays disabled, with "Select records first.", until some rows are selected.

The rows' checkboxes select records for the bulk actions, and a record shows a checkbox only when at least one of them allows it. A selected row is tinted in the panel's primary color, in light and dark mode alike, and tells assistive technology that it is selected. The checkbox in the header selects or clears the whole page, and shows a minus while only some of the page's rows are selected.

A selection holds the rows that the user ticked, on any page, or every record that the list matches. A change of the search, a filter or the tab clears it, and unticking a row of an "all matching" selection turns it back into a selection of the rows still ticked. As soon as a row is selected, the [selection bar](actions.md#the-selection-bar) floats over the table without pushing its rows aside. It stays in view at the top of the table as the page scrolls, or at the bottom of the screen on a phone or a touch screen. It counts the selection, offers to select every record that the list matches, and shows two or three bulk actions as buttons, with the rest in a "More actions" menu.

A bulk action runs on 1,000 records at most, or on the number that `.max_selectable_records(500)` sets, and on none at all when the selection holds more, so the bar offers every matching record only when they fit within that limit. `.select_current_page_only()` takes the offer away, so a selection holds only the rows that the user ticks, page by page, which suits a cursor-paginated table, since it has no total to select.

`.selectable()` shows the checkboxes on a table without bulk actions, for record actions that read the selection with [`access_selected_records`](actions.md#actions-that-read-the-selection). This is how an editor at The Forge copies a post's category to the posts selected beside it.

## Read-only tables

`.read_only_when(PostPolicy::read_only)` makes the table read-only for the users whom a `#[policy]` method without a record allows, which the panel asks on each request. Such a user reads the list, searches, filters, sorts and pages it, and opens its records, while the table offers them none of its actions:

- no row action, no toolbar action, the export included, and no table header action;
- no checkbox, since there is no bulk action to select for;
- no column `action`, and no action in the empty state.

The server enforces it too. A run of one of the list's actions by such a user, through a hand-made request, gets a `403`: a bulk action always does, a record's action unless the record's edit or View page offers it in its header, and an action that runs on no record unless a page's header offers it. The record's pages keep their own actions, and the page's header and its New button stay as their own authorization says. A Viewer at The Forge reads the posts list this way, without a button that would only answer that they can't.

## The viewer's layout

Behind the Columns button above the table, the column manager lets each user arrange the list for their own work, with no code in the resource. It lists every column, each with:

- a checkbox that shows or hides a `toggleable()` column, disabled for the other columns;
- a field for the column's width in pixels, from 48 to 960, which lets the column fit its content again once cleared;
- Pin, which keeps the column at the start of the table, after the selection checkboxes, at the width it had when pinned, while the other columns scroll sideways under it;
- arrows that move the column up or down, among the pinned columns or among the rest.

Under the list, Compact and Comfortable set how dense the rows are. Changes gather in a draft until Apply, so the table doesn't shift at every click, and "Reset layout" returns the draft to the table as the resource declares it. Every control is a checkbox, a button or a number field, so a keyboard and a screen reader change the layout as well as a pointer does.

The Columns button shows once a column is `toggleable()`, so a table whose columns always show, such as The Forge's categories list, has none. The manager opens as a dropdown, or as a modal with `.column_manager_layout(ColumnManagerLayout::Modal)`, which suits a table of many columns, and `.column_manager_columns(2)` lays its list out in that many columns, from one to four. Rows start compact, unless `.density(TableDensity::Comfortable)` gives them the room of the comfortable density until the user chooses, as the moderation queue does for the two lines of each comment and for tapping on a phone.

The browser keeps each user's layout for each panel and resource, so it survives reloads and later visits until the user logs out, and it never reaches the server. When a deploy removes or renames a column, that column drops out of the stored layout and the rest of the layout stays. A browser that keeps no storage, as some private windows don't, shows the declared layout at every visit. A card shows the columns that its user shows, in the order that their layout keeps.

On The Forge's posts list, an editor pins the title to keep it in sight while reading across the row, hides the slug and widens the stage, and each admin of the newsroom keeps the columns they read most at the start.
