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
- [The table's look](#the-tables-look)
- [Wide tables](#wide-tables)
- [Phones and cards](#phones-and-cards)
  - [Layouts of cards](#layouts-of-cards)
- [Search](#search)
- [Sorting](#sorting)
- [Grouping](#grouping)
- [Pagination](#pagination)
  - [Pages without a count](#pages-without-a-count)
  - [Infinite scroll](#infinite-scroll)
- [Client-side tables](#client-side-tables)
- [Tabs](#tabs)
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

## Introduction

Each resource builds the table of its list page in its `table` method. The table holds the columns and everything around them: the [filters](filters.md), the tabs, the search, the sort, the groups and the pagination. `columns` accepts a tuple of up to 32 columns, in any mix of kinds, or an array or a `Vec` of columns of one kind. Every call appends its columns to those declared before it, and so do [`column_group`](#column-groups-and-headers) and [`columns_layout`](#layouts-of-cards).

A column names a typed column of the model, such as `Post::title`, and never a string. Its formatting options exist only for the value types they fit: `date_time()` compiles on a timestamp or a date, `money("VND")` on a number, `bulleted()` on a list and `IconColumn::boolean()` on a `bool`, and each fails to compile on any other type.

The URL carries the list's whole query, as in `/admin/posts?search=rust&sort=-published_at,title&group=stage&filter[stage][]=draft&page=2`, so a bookmark or a link that one colleague sends another opens the same filtered list. The server takes from the URL only what the table declares, which is its searchable and sortable columns, its sort methods, its groups, its filters and its tabs, and disregards every other parameter.

The browser also keeps each user's last query on every list. A user who returns to a list without a query, through the sidebar or after a save or a delete, finds that query restored, while a list that the browser loads by its address, from a bookmark or a reload, shows what the address asks for. A user's [default view](panel.md#saved-views) of a list goes ahead of both whenever the list opens without a query: the list opens on the view's query, which the address then shows. Everything the browser keeps for a user is stored under their ID: their lists' queries, their tables' [layouts](#the-viewers-layout), whether they paused a list's [polling](#empty-states-and-polling) and the records they opened last. Other people who use the same browser never see it, and logging out erases all of it. A list whose searches are private in themselves calls `.without_query_persistence()` and keeps no query at all: The Forge's staff look subscribers up by email address, and the browser drops those searches as soon as they leave the list.

Whenever a search, a filter, a tab, a sort, a group or a page change is loading, the current rows dim but keep their place, and the next rows take over when they arrive. Screen readers hear what the table holds once its records have been still for half a second, through the pagination's summary, such as "Showing 1 to 10 of 12 results", which announces a search typed one letter at a time just once. A long page paints its first 20 rows straight away and the remainder right after them.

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

A cell that none of these can draw belongs in a [custom column](plugins.md#custom-fields-columns-and-entries). Its Rust type names a component and types the props it receives, and the application's asset module draws the cells: as a component of the panel's [renderer](renderers.md), which with `halogen-react` is a React component, or as a custom element, which needs no framework and works under every renderer. The Forge's venues list links each venue's coordinates to the map through one.

## Options of every column

Columns of every kind accept these options:

- `label` sets the header in plain words, or as a key of the application's [catalog](panel.md#languages) to head the column in the user's language. Without it, the header is the column's name in sentence case.
- `header_tooltip` adds a help button next to the header, whose accessible name is its explanation. The explanation opens while the pointer rests on the button or the keyboard focuses it, and pressing the button toggles it, which makes it usable on touch screens, where nothing hovers.
- With `toggleable()`, each user can hide the column from the column manager; `toggleable_hidden_by_default()` goes further and keeps it out of sight until a user asks for it (see [The viewer's layout](#the-viewers-layout)).
- Placement takes three options: `alignment(Alignment::Center)` for where the content sits in each cell, `width("8rem")` for a fixed column width, and `visible_from(Breakpoint::Md)` for the smallest screen that shows the column at all.
- `wrap_header()` breaks a long header over several lines rather than widening its column for it. `vertical_alignment(VerticalAlignment::Start)` holds the cells' content at the top of a row that a longer cell stretches, or at the bottom with `End`, where it otherwise sits in the middle. `grow()` hands the column whatever width the other columns leave (see [Column groups and headers](#column-groups-and-headers)).
- `sort_nulls(Nulls::First)` lets records that lack a value lead a sort by the column (see [Sorting](#sorting)).
- `visible_when(PostPolicy::view_fee)` reserves the column for the users that a record-less `#[policy]` method lets through, and `hidden()` withholds it from all users.

A column hidden from a user leaves no trace on their page. The server strips its values from the records before it sends them, its [closures](#cells-that-follow-their-record) never run, and the user can neither search, sort nor filter the list by it. This is how The Forge keeps what the magazine pays its writers out of the writers' sight.

## Text columns

`TextColumn` renders its value as text, in whatever shape its options give it. Booleans come out as Yes or No, translated for the viewer, until `labels` gives `true` and `false` words of their own; the subsections after this one deal with dates, numbers, lists and rich text.

`badge()` draws the value as a badge, gray until `color` or `colors` gives it a color, and `labels` puts a label in the value's place. Both `colors` and `labels` take pairs of a value, typed as the column's own values, and what to show for it, as in `(true, Color::Success)` on a `bool` column, in the same way that an `IconColumn` keys its `icons` and `colors`. When two pairs name the same value, the later one applies. A `halogen::Color` is `Primary`, `Gray`, `Success`, `Warning`, `Danger` or `Info`, and each one follows the panel's [brand colors](panel.md#branding-and-theme).

An enum can supply the labels, the colors and the icons together. `Stage::options()` gives the labels of an enum that implements `halogen::HasOptions`, and `Stage::colors()` and `Stage::icons()` give the colors and the icons of one that derives `halogen::HasColor` or `HasIcon` (see [Choices](fields.md#choices)). A stage then looks the same in the form, on the list and on the View page.

The remaining options shape each cell:

- `description(Post::excerpt)` reads a second column of the record and prints it beneath the value, small and muted.
- `limit(60)` trims long text to that many characters, `words(12)` to that many words, and in both cases hovering reveals the whole text. `wrap()` allows the text onto several lines, while `line_clamp(2)` allows it that many lines and no more.
- Type follows three options: `size(TextSize::ExtraSmall)`, between `ExtraSmall` and `Large` with the table's `Small` as the default; `weight(FontWeight::SemiBold)`, between `Thin` and `Black`; and `font_family(FontFamily::Mono)`, which chooses among the panel's `Sans`, `Serif` and `Mono` fonts.
- Text from `prefix` comes before the value and text from `suffix` after it, while `icon` leads the value with an icon. `tooltip` wraps the value in a button that explains every cell when hovered or focused.
- `copyable()` puts a copy button in the cell; on the tags list, editors use it to grab a hashtag for a social post.
- `placeholder("Uncategorized")` writes muted text into an empty cell. `default(0)` instead stands in for a missing value with a value of the column's type, which the column formats like any other.
- `action::<Approve>()` makes the value a button for one of the resource's [record actions](actions.md#record-actions), run on that row: clicking a pending comment's status approves the comment. Rows that don't offer the action, or where it is disabled, show the plain value, and screen readers announce the button by value and action, as in "Pending: Approve". The panel refuses to boot when the action is missing from the resource's `record_actions`.
- `without_click()` exempts the column's cells from the row's click behavior (see [What a click on a row does](#what-a-click-on-a-row-does)), so users can select and copy its text.

Because the buttons of `tooltip`, `copyable()` and `action` live inside the cell, a column with any of them, or with `without_click()`, can't be the one that carries the row's link (see [Opening a record](#opening-a-record)).

The posts list is The Forge's widest table, and it draws on many of these options. It colors each post's stage, names its author and its category, pins the featured posts, gathers the columns of a post's publication under one heading, and shows the fee to admins alone. Its rows can be selected for "Copy category to selected" (see [Selecting records](#selecting-records)), its column manager opens as a modal that lists the columns side by side in two columns (see [The viewer's layout](#the-viewers-layout)), a Viewer reads it [read-only](#read-only-tables), and an empty list offers to sync the syndication partners' feed (see [Empty states and polling](#empty-states-and-polling)):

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

### Dates and times

`date_time`, `date` and `time` format a timestamp in the viewer's locale and in the [panel's time zone](panel.md#time-zones), and `since` says how far the moment lies from the present, in the past or ahead, as in "3 days ago". A timestamp without one of these options shows as it is stored.

- `date_style(DateStyle::Full)` controls how much of the date is spelled out, from `Short` ("3/4/26") to `Full` ("Wednesday, March 4, 2026"), and `time_style` controls the time likewise. Without them, a date is `Medium` and a time `Short`.
- `date_tooltip()`, `date_time_tooltip()`, `time_tooltip()` and `since_tooltip()` reveal the moment in another form on hover or focus of the value, such as the exact time behind a `since`, or how long ago it was behind a `date_time`.
- `timezone("America/New_York")` shows a timestamp in that IANA zone in place of the panel's, for a moment that belongs to a place. The Forge's newsletter issues read their send time in the newsletter's own zone this way, wherever the editor is. A zone that the IANA database doesn't know fails the panel's boot.

Calendar dates and wall times, `civil::Date` and `civil::DateTime`, carry no zone and read identically for every viewer, so the panel fails to boot when `timezone` is set on one.

### Numbers

`numeric(2)` shows a number with that many decimal places, in the viewer's locale, and `money("VND")` shows it as an amount of that ISO 4217 currency, with the currency's own number of decimal places unless `numeric` sets another. A currency code of anything other than three letters fails the panel's boot. A number without one of these options shows as it is stored.

- `divide_by(100)` scales the number down before display, for amounts kept in cents; exports apply the same division, and dividing by 0 stops the panel from booting.
- `locale("vi-VN")` formats the number by a fixed BCP 47 locale instead of the viewer's, for figures that readers expect in one country's notation. Anything other than a language tag stops the panel from booting.
- `compact()` abbreviates the number, as in "1.2K" or "₫12M", for figures read for their magnitude rather than their exact digits.

Every formatted number is aligned to the end of its cell.

### Lists

A list shows its items separated by commas. `list()` puts each item on a line of its own, and `bulleted()` starts each of those lines with a bullet. `limit_list(2)` shows that many items followed by a count of the rest, and `expandable_limited_list()` adds a button under the list that reveals the rest and hides them again. With `badge()`, each item is a badge of its own.

`separator(",")` splits a text column into the items of a list at each separator, for a column that stores its items in one string, and the items then show as those of any other list.

### Markdown and HTML

A text column renders as Markdown with `markdown()` and as HTML with `html()`. Before any page receives it, the server converts the text to HTML and cleans it with the [rich editor's](fields.md#files-and-rich-content) allow-list, so a `<script>` or an `onerror` that a reader typed never gets to the browser, let alone runs there. Emphasis, code and links survive, and `line_clamp` trims a long text to its opening lines. Since the rendered HTML can contain its own links, such a column never carries the row's link.

The Forge's readers write their comments in Markdown, and the moderation queue under [Tabs](#tabs) shows each comment's first two lines with `markdown().line_clamp(2)`.

## Cells that follow their record

A fixed option gives every cell of a column the same look. Four closures instead give each record's cell a look of its own:

- `description_using(|comment: &Comment| comment.author_email.clone())` sets the line beneath the value from the record, where `description` would read a fixed column;
- `tooltip_using` gives the value its own hover and focus text, in place of `tooltip`'s;
- `color_using(|meetup: &Meetup| ..)` decides each value's `Color`, which `color` and `colors` otherwise fix by value;
- `icon_using(|post: &Post| post.featured.then_some(Icon::Pin))` picks the `Icon` before the value per record, where `icon` sets one for all.

A `TextColumn` takes all four. An `IconColumn` takes `tooltip_using`, `color_using` and `icon_using`, which override the icons and colors that it keys by value. Every closure returns an `Option`, and `None` leaves the cell to the column's fixed options.

Each closure runs server-side on the complete record, once per row of the page in view. That lets it read columns absent from the table, such as the email address shown under a commenter's name, while those columns stay on the server. What the closures return is a typed color or icon, never a CSS class, which keeps every cell within the panel's design and its Content Security Policy. The results ride along with their row under its `$cells` key, and cells that no closure touched add nothing there. [`record_color`](#the-tables-look) does the same for a whole row.

## Relationship columns

`TextColumn::relationship(Post::user, User::name)` reaches through a relation and displays a column of the related record, leaving the cell blank when there is none. Search works through any kind of relation; sorting works only through a `#[belongs_to]` relation, the kind whose foreign key is on the record itself, and the panel won't boot with a sortable column through any other.

When the relation leads to many records, one of these constructors condenses them into a single value:

- `TextColumn::count(Post::comments)` gives their number, and is the only summary a user can sort by.
- `TextColumn::exists` says whether there is at least one, as Yes or No in the viewer's language, and `IconColumn::exists` says it with a check or a cross, which `true_icon`, `false_icon`, `true_color` and `false_color` change.
- `TextColumn::sum` totals one of their columns, and reads 0 for a record with none.
- `TextColumn::avg` gives the mean of one of their columns, and is blank when no related record has a value.

Users can't sort or search by `exists`, `sum` or `avg`. However many rows a page has, its related records or their aggregates take a single extra query, rather than one query per row. The Forge's staff list adds up each writer's output like this: the Fees header carries a tooltip explaining the sum, the long "Average reading time" header wraps over its narrow figures, and borders separate the figures for reading across:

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

`IconColumn` turns each value into an icon, chosen through `icons` and colored through `colors`; values with no icon leave the cell empty. Icons come from lucide, as `Icon::MapPin`, or from the application's asset module, which registers them under a name that the column gives as `Icon::custom("forge-anvil")` (see [Icons](panel.md#icons)). `size(IconSize::Small)` scales the icons between `ExtraSmall` at 12 pixels and `TwoExtraLarge` at 32, and they are `Large`, 20 pixels, when no size is given.

For a `bool` column, `boolean()` shows `true` as a check in the success color and `false` as a cross in the danger color, and screen readers announce them as Yes and No in the viewer's language. `true_icon`, `false_icon`, `true_color` and `false_color` restyle either side, and using any of them is enough to make the column boolean. `IconColumn::exists` uses the same pair of icons to say whether a record has related records (see [Relationship columns](#relationship-columns)).

`IconColumn::list(Meetup::audiences)` turns each item of a list into an icon, keying its icons and colors by item, and lines them up on one line, or lets them wrap onto more with `wrap()`. Screen readers announce every icon by its item, so the icons tell what the list contains.

`ImageColumn` displays an image: the one at the URL in its column, or, given `disk`, the file stored on that disk at the column's path, as a `FileUpload` leaves it:

- Files on the disk named `public` load from their public URLs; files on any other disk load from signed URLs valid for 30 minutes, which the panel signs only for records the user may view. `visibility` chooses between the two outright.
- The column won't compile until it states what its images mean. `alt` supplies the text that screen readers announce instead of the image, and `decorative()` marks images that tell nothing beyond what the row already says.
- `image_height` sets the images' height in pixels, 40 unless set, and `image_width` sets their width, without which each image keeps its proportions; `image_size` sets both at once. `circular()` crops the images to circles and `square()` to squares, and `default_url` gives an image to the records that have none, as The Forge's staff list does for the members of staff who haven't uploaded a portrait.
- Several images line up side by side, wrapping onto more lines with `wrap()`. `stacked()` makes each overlap the one before by 8 pixels, or by what `overlap` sets, and surrounds it with a ring of the page's background, 2 pixels wide unless `ring` sets 0 to 8, to keep it distinct from its neighbor. `limit(3)` shows that many images followed by a count of the rest.

On the meetups list, a row tells whether the meetup is online or at a venue, how full it is, whom it is for and whether its agenda is drafted, and a cancelled meetup's start turns red, with the reason on hover:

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

The venues list stacks each venue's photos at the top of its card, as [Layouts of cards](#layouts-of-cards) shows.

## Color columns

`ColorColumn` shows a CSS color, such as `#2563eb`, as a small swatch next to the color's text in the panel's monospace font. A column of color lists shows one swatch per color, wrapping onto more lines with `wrap()`. `copyable()` adds a copy button, `sortable()` lets users sort by the column, and `searchable()` adds it to the search when it holds text.

Every section of The Forge has an accent color on the website. The categories list shows it on each row, and a designer copies it from there into the website's theme. The magazine has a handful of sections, so the list holds them all and the browser sorts and searches them (see [Client-side tables](#client-side-tables)):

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

## Column groups and headers

`.column_group(ColumnGroup::new("Publishing", (..)))` appends its columns to the table as `columns` does, and heads them with its label in a row above their own headers, which screen readers read as the heading of the columns beneath it. The Forge's posts list gathers whether a post is published, when, and until when it stays up under "Publishing". A group's heading is centered unless `alignment(Alignment::Start)` names another side, and `wrap_header()` breaks a long one over several lines.

A group spans those of its columns that show side by side. A column that a user [hides](#the-viewers-layout) leaves the group, and a column that a user moves away from its group splits the heading in two. A group whose columns are all hidden from a user, by `visible_when` or `hidden()`, disappears from their page. A column group arranges the headers; [grouping](#grouping) the records is another feature.

Any column header can use `wrap_header()` as well, when it is longer than every value under it. Where one tall cell stretches a row, the row's other cells center their content vertically, or with `vertical_alignment(VerticalAlignment::Start)` hold it at the top, level with the tall cell's first line. `grow()` makes one column absorb the spare width when the table is narrower than its page, instead of spreading that width over every column.

## The table's look

- `.heading("Pending comments")` titles the table, which also gives it its accessible name, and `.description(..)` puts a line of text beneath that title. A dashboard [table widget](panel.md#widgets) uses its own heading and description for its table, as The Forge's "Pending comments" widget does.
- `.striped()` tints every other row, which guides the eye along a row of a long table, as on the subscriber list. `.column_borders()` draws lines between the columns as well as between the rows, as between the staff list's figures.
- `.record_color(|comment: &Comment| ..)` tints a record's whole row, or its card, in the `Color` that the closure returns, and leaves it untouched for `None`. The closure runs on the server for each row of the page, as the [cells' closures](#cells-that-follow-their-record) do, and its color travels with the row, under its `$color` key. The row takes the color's subtle shade, on which its text and badges keep their contrast in light and dark mode alike. The moderation queue tints spam in the danger color, in whichever tab it shows.

## Wide tables

A table wider than its page scrolls sideways inside its own frame, while the page never scrolls sideways at all. As the page scrolls down, the table's header stays in view just under the panel's top bar until the table ends, so a long list such as The Forge's subscribers keeps its column names in sight.

Three columns stay fixed as the rest slide sideways beneath them, and a shadow appears on whichever edge hides more content:

- leading the row, the selection's checkboxes, joined by the expand chevrons when rows [expand](#expanding-a-row);
- next, past the checkboxes and any column the viewer has [pinned](#the-viewers-layout), the column that carries the row's link, which is usually the record's title (see [Opening a record](#opening-a-record));
- closing the row, the row actions, which therefore never scroll out of reach.

The row actions follow every other column, as `RecordActionsPosition::AfterColumns` places them by default. `.record_actions_position(RecordActionsPosition::BeforeColumns)` moves them between the checkboxes and the other columns, and `RecordActionsPosition::BeforeCells` ahead of every column, the checkboxes included. They hold their place in any of these positions. The moderation queue leads each row with its actions, so a moderator approves a comment or marks it as spam without reading across the row.

## Phones and cards

On a phone, a row holding every column would run several screens wide. So beneath the `sm` breakpoint, 640 pixels, each record becomes a card, in the manner of Filament's `stackedOnMobile()`, and Halogen makes this the rule for all tables: any list may be the one someone works through on a phone, as The Forge's moderators clear the comment queue from theirs, scrolling on through its [older comments](#infinite-scroll).

Each card begins with the record's title, which holds the link to the record (see [Opening a record](#opening-a-record)), followed by the user's other visible columns with their labels above their values. The checkbox sits at the card's start and the row actions at its end, all reachable without sideways scrolling. With no header to click, cards get a sort select above them, listing each sortable column in both directions, plus the default order when the table has no default sort of its own; a sort of [several levels](#sorting) shows there as none of them. A [grouped](#grouping) list heads each group's cards with the group's title. The search, the filters, the tabs, the grouping, the selection bar and the pagination work above the cards as they do above rows.

To keep rows on phones, call `.without_stacked_on_mobile()`; the rows then scroll sideways there as on any other screen (see [Wide tables](#wide-tables)).

### Layouts of cards

`.columns_layout((..))` adds its columns to the table just as `columns` would, but turns every record into a card at all widths, with these layouts arranging the card:

- `Split::new((..))` places its parts in a row, such as a venue's photos next to its name; `from(Breakpoint::Md)` keeps that row from the breakpoint upward and stacks the parts on smaller screens. Parts are as wide as their content, apart from stacks, panels and columns that `grow()`, which divide the leftover width between them.
- `Stack::new((..))` piles its parts vertically, lined up at the start, or at another edge given by `alignment(Alignment::End)`.
- `Panel::new((..))` groups its parts on a muted background below the rest of the card, for details a reader looks up only when needed. With `collapsible()` a button toggles it, and `collapsed()` has it start closed.

Layouts can sit inside one another, each holding a tuple of up to 32 columns and layouts. Columns in a layout drop their visible label, though screen readers still announce it ahead of the value. `.content_grid(Breakpoints { md: Some(2), xl: Some(3), ..Breakpoints::default() })` arranges that many cards per line from each breakpoint upward, and without it every card takes a full line. Showing and hiding the layout's columns still happens in the column manager, and sorting them in the select above the cards.

Venues are places that one picks by their photos, so The Forge lists them as a grid of cards. A card opens on the venue's stacked photos, puts the name and city next to the capacity, or over it on a phone, and tucks the venue's map location into a panel that an organizer unfolds when working out how to get there. The meetups' venues stay a few dozen, so an organizer sorts and searches them in the browser while planning (see [Client-side tables](#client-side-tables)):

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
            .client_side()
    }
}
# fn main() {}
```

## Search

The search box appears once the list has something to search, and not before. A text column becomes searchable with its own `searchable()`, while the table-level `.searchable((Post::id, Post::slug))` brings in model columns of any type, shown in the table or not. A computed column has no database column to search in, so `searchable_by([Subscriber::first_name])` names the model columns that stand in for it, and another call appends columns of another type. Text columns match the words inside them; every other column matches a word that parses to its type and equals its value, so typing `42` finds post 42.

The input is broken into words, and a record matches when each word, or each `"quoted phrase"`, occurs in some searchable column, so "rust release" finds "Release notes for Rust". With `.split_search_terms(false)` the input is searched as one piece, which is what The Forge's moderators want when they paste a spam phrase verbatim. The server reads no more than the first 1,000 characters of a search, and treats an input longer than 50 words as a single piece. [Markdown and HTML](#markdown-and-html) columns are searched in the text the database stores.

The box's placeholder names what the search looks in, as "Search Title or Author", and `.search_placeholder("Search title, author, slug or ID")` puts the table's own words in its place: The Forge's editors paste a post's address or its ID from a link, and the posts list's placeholder says that it takes them. The box searches once the user has stopped typing for half a second, or for as long as `.search_debounce(Duration::from_millis(250))` sets. `.search_on_blur()` searches only as the box loses the focus or the user presses Enter, for a search that costs the database much.

A column with `searchable_individually()` gets a box of its own beside the list's, which searches that column alone and travels in the URL as `search_columns[email]=..`. The server takes such a search only for a column that the user sees and that searches this way. The column stays in the list's own search too, unless `without_global_search()` keeps it to its box. The Forge's support staff look a reader up by the address that a bounce names, or by the name that a reader signs with, and never want one to find the other, so the subscribers list gives each its own box (see [Pagination](#pagination)).

`.search_using("full_text")` hands the list's search to the resource's method marked `#[search("full_text")]`, as in `fn full_text(query: Builder<Post>, user: &User, search: &str) -> Builder<Post>`, for a search that no column's text holds, such as a full-text index. The method then receives the whole search, the searchable columns take no part in it, and the placeholder names no column. The columns' own boxes keep searching their columns. The panel refuses to boot when the table names a method that the resource doesn't mark, or the resource marks one that the table never names.

Searches are blind to case and accents: "pho" and "PHỞ" each find "Phở", and "huong" turns up Trần Thị Hương's posts through the author column. The databases get there differently:

- **PostgreSQL** relies on its `unaccent` extension, created by a migration of the application:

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

- **MySQL and MariaDB** rely on accent- and case-insensitive collations, `utf8mb4_0900_ai_ci` for MySQL and `utf8mb4_uca1400_ai_ci` for MariaDB.
- **SQLite** only folds the case of ASCII letters, just as its `LIKE` does, so "pho" finds "Pho" and misses "Phở" and "PHỞ": laravel-rust has no means to fold Unicode text on a SQLite connection.

With `without_search_folding()`, a text column matches only the exact text, accents and case as typed. The Forge's redirects list searches its old paths that way:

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

A [client-side table](#client-side-tables) searches in the browser instead, by rules of its own.

## Sorting

Clicking a `sortable()` column's header sorts the list by that column, recorded in the URL as `sort=title`, or `sort=-title` for descending, and clicking it again turns the order around. A shift-click adds the column to the sort as its next level instead: `sort=stage,-published_at` sorts by stage, and the posts of one stage by their publication time, the latest first. A list sorts by five levels at most, and the server keeps only the levels that the table allows. With several levels, each sorted header shows its level's place in the sort, and the first level's header tells screen readers how the list is sorted. On phones, the select above the [cards](#phones-and-cards) takes the headers' place.

`.default_sort(Comment::created_at, SortDirection::Desc)` applies when the URL requests no sort, shows the arrow in that column's header, and permits that sort even on a column that isn't `sortable()`. `.default_sort_by([Sort::asc(Post::stage), Sort::desc(Post::published_at)])` sets a default of several levels, as the posts list reads in the order of the workflow's stages, the latest published first within each. A computed column lacks a database column to sort on, so `sortable_by([Subscriber::first_name, Subscriber::email])` lists the model columns that stand in for it, one after the other, and another call appends tie-breakers of a different type.

Some orders live in no column. `Sort::using("next_occurrence", SortDirection::Asc)` among the levels of `default_sort_by` sorts through the resource's method marked `#[sort("next_occurrence")]`, which receives the query and the direction and adds its own orders, and the URL may then name it as a level of its own, as `sort=-next_occurrence`. The panel refuses to boot when a sort names a method that the resource doesn't mark, or the resource marks one that no sort names. Organisers plan ahead, so the meetups list puts the coming meetups first, the soonest on top, then the cancelled ones, then those past:

```rust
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

On every database, two rules govern each column that a sort uses, those of `sortable_by` and `default_sort_by` among them:

- Empty values go last, ascending or descending. Drafts at The Forge have no publication date, so sorting by Published at puts them after the published posts both ways. `sort_nulls(Nulls::First)` sends them to the top instead, which the newsletter uses to list unscheduled issues before scheduled ones.
- Text is ordered alphabetically with upper and lower case mixed together. PostgreSQL, MySQL and MariaDB use the database's collation, which for a UTF-8 database follows the language, and SQLite uses `NOCASE`, which folds only ASCII letters. `sort_collation(Collation::Binary)` orders a text column by code point instead, capitals first, which suits paths and codes.

The records' key ends every sort, in the direction of its last level, so records that every level orders alike keep one order from page to page. A table that pages [by cursor](#pages-without-a-count) compares the stored values of its sort columns from one page to the next, so its text follows the database's own order.

## Grouping

`.groups([..])` lets the user group the list's records, from a "Group by" select above the table. Grouped, each group's records follow each other under a row that names the group, and the URL records the group as `group=stage`, or `group=-stage` from the highest value down. The server orders the records by the group before the sort, so the sort orders the records within each group, and keeps `group` only when it names one of the table's groups. Each page carries where its groups start and end, read with its records, and a group that a page ends inside goes on under its row again at the top of the next page.

- `Group::new(Post::stage)` groups by a column's value, each group titled by the value, and records without a value gather under "None". `labels(Stage::options())` titles each group by its value's label instead, and orders the groups as the labels are, rather than by value, with the values that have no label after them.
- `Group::date(Comment::created_at)` groups a timestamp, date or date-time column by its day in the [panel's time zone](panel.md#time-zones), each row showing its day in full in the viewer's locale.
- `label("Received")` names the group in the select, which otherwise names it after its column.
- `collapsible()` makes each group's row a button that hides its records and shows them again.
- `descending()` orders the groups from the highest value down when the user picks the group, as a queue shows its newest day first. The select offers every group in both orders.

`.default_group(Group::date(Comment::created_at).label("Received").descending())` groups the list while the URL names no group, and an empty `group=` lists the records ungrouped.

A table that pages by cursor, with [infinite scroll](#infinite-scroll) among them, orders by columns alone, the group's column first, and its cursor can't hold `NULL`. It groups only by a column that never holds `NULL`, with each group titled by its value rather than by `labels`, and the panel refuses to boot with any other group, naming the group's column. A list that scrolls infinitely joins a group that one page ends inside to its continuation from the next page, under one row. A [client-side table](#client-side-tables) has no groups.

The editors' weekly plan at The Forge is the posts list grouped by stage, in the workflow's order from Pitch to Published, with each stage's posts sorted by their publication time; an editor collapses a stage once it is dealt with. The moderation queue under [Tabs](#tabs) works through the comments a day at a time, grouped by the day they arrived:

```rust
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

## Pagination

Unless told otherwise, a table pages by number and reports its total number of records. Users choose 10, 25, 50 or 100 rows per page. `.paginated([25, 50, 100])` changes the sizes offered; a request for a size outside them falls back to the default size, set by `.default_pagination_page_option(50)` or else the first size offered. No page holds more records than a [selection](#selecting-records) may, 1,000 unless `max_selectable_records` sets fewer, and the panel refuses to boot with a larger size. `.all_pagination_page_option()` adds "All" after the sizes, a page of as many records as a selection may hold rather than of every record, so that the page stays bounded; past that many records, the pages go on.

The pager offers the previous and the next page and a button for each page around the current one, with the first and last two, and an ellipsis for the pages it leaves out. Whenever it leaves some out, a "Go to page" field beside it takes the number of a page and goes there on Enter. `.extreme_pagination_links()` adds links to the first and the last page on either side of the pager, for a list that runs to many pages. On a phone, the pager shows the current page of the total in place of the page buttons and the field.

`.without_pagination()` shows every record on one page, with no page sizes, for a table whose records stay few. That page also holds no more records than a selection may, and when more match, previous and next page past them.

Subscribers at The Forge run to many pages, so their list links to its first and last pages, where support finds the readers who signed up first and those who signed up last. Not every reader gives a last name, so the name column sorts by first name, then by the email address that every reader has, and searches both names. The address and the name each have a search box of their own for support. The rows are striped to help the eye stay on one reader, and the list remembers no query, because staff search it by readers' email addresses:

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
            .extreme_pagination_links()
            .paginated([25, 50, 100])
            .default_pagination_page_option(50)
            .without_query_persistence()
    }
}
# fn main() {}
```

### Pages without a count

On a large table the count itself is slow, so three modes do without it:

- `.simple_paginate()` gives only previous and next buttons, and loads one more record than the page shows to find out whether there is a next page. With `extreme_pagination_links`, it links to the first page alone, since it knows no last page.
- `.cursor_paginate()` gives only previous and next as well, but pages from a cursor instead of an offset, so far-off pages load as fast as the first. The Forge's talks page through their reviews this way, in the Reviews relation manager.
- `.infinite_scroll()` pages by cursor too, and loads the next page as the list's end scrolls into view (see [Infinite scroll](#infinite-scroll)).

A cursor stores the sorted columns' values, which can't be `NULL`, so a table that pages by cursor may sort only by columns that never hold `NULL`, `sortable_by` and the default sort included, and never by a `count` or a `Sort::using` method; it groups by such columns alone, as [Grouping](#grouping) says. Any other sort or group keeps the panel from booting, and the error names it and its column. Without a total, a list offers no [selection of every matching record](#selecting-records).

### Infinite scroll

`.infinite_scroll()` has no pager: once the end of the list's rows, or of its cards on a phone, scrolls into view, the next page loads after the cursor, with "Loading more" for screen readers, and its records join those above. The list's address stays as it is, so a reload or a link opens the first page. A change of the search, a filter, the sort, the group or the tab starts again from the first page, and a [selection](#selecting-records) holds rows from every page loaded. A list that [polls](#empty-states-and-polling) refreshes while it shows its first page alone, and holds still once the user has scrolled past it, which would otherwise take the pages below away. A table that another page embeds, a [relation manager's](resources.md#relation-managers) or a [table widget's](panel.md#widgets), pages with previous and next instead.

The moderation queue under [Tabs](#tabs) scrolls this way: moderators read it from the newest comment down, on a phone as often as not, and the older comments come in as they reach the last.

## Client-side tables

`.client_side()` sends every record that the filters and the tab keep at once, as `without_pagination` does, and lets the browser sort and search them without asking the server. A click on a header, or a word in the search box or in a column's own box, reorders or narrows the rows at once, and the URL still records the sort and the searches, so a reload or a link opens the same view. The filters and the tabs still ask the server, which sends every record that they keep.

The browser sorts text without regard to case, and every other value as it compares, which puts ISO 8601 dates and times in time order. It searches the values that the searchable columns hold, without regard to case, for the input as one piece: unlike the server's [search](#search), it doesn't split the input into words and doesn't fold accents, so "pho" misses "Phở".

The browser can't do everything that a server can, so the panel refuses to boot when a client-side table asks it for:

- a group;
- a sort through a `Sort::using` method, or through columns other than the column's own, as a computed column's `sortable_by` does;
- a search through `search_using`, or in a model column that no column of the table shows;
- paging by cursor, as `cursor_paginate` or `infinite_scroll` called after it would;
- a `max_selectable_records` above the row cap, the 1,000 records that a client-side table sends at most.

Past the row cap, previous and next page past the rest, and the browser sorts and searches the page that it holds. The Forge's categories list (under [Color columns](#color-columns)) and its grid of venues (under [Layouts of cards](#layouts-of-cards)) are client-side: the magazine has a handful of sections and a few dozen venues, which editors and organizers sort and search often.

## Tabs

`.tabs([..])` adds a row of tabs above the list. The open tab is named in the URL, as `?tab=pending`, and with no tab named the first one is open, or the one that `.default_tab("approved")` names; a name that no tab has fails the panel's boot. `Tab::new("pending")` is labeled "Pending" after its name until `label` gives it other words or a catalog key, and `icon` sets an icon before the label.

Three options keep a tab to some of the records, and a record must satisfy every one that the tab sets:

- `filter(Comment::status, CommentStatus::Pending)` keeps the records whose column equals the value, or is `NULL` for a value of `None`.
- `constraint(Post::reviewer_id, Is::Null)` keeps the records whose column is as an `Is` says: `Null`, `NotNull`, `Above`, `AtLeast`, `Below` or `AtMost` a value, or `OneOf` several.
- `query("scheduled")` keeps the records that the resource's method marked `#[tab("scheduled")]` keeps, for a condition that no column holds, such as one on the time of the request. The panel refuses to boot when a tab names a method that the resource doesn't mark, or the resource marks one that no tab names.

`badge_count()` displays the tab's number of records, however the table pages, and `badge_color(Color::Warning)` colors the badge, which is gray otherwise. The counts load after the list, one count query for each tab that shows one, so they never hold the list back.

The posts list gives the editors their queue, "Needs review", of the posts in review that no editor has taken on yet, its count in warning, and "Scheduled", of the posts whose publication time is still to come, which the site will publish by itself:

```rust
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

The moderation queue at The Forge gives each comment status a tab, with the pending comments' count in warning and the spam's in danger, and works through the comments a day at a time, grouped by the day they arrived with the newest day and the newest comments first, scrolling on to the older ones. Every row presents the comment with its reader's formatting, puts the reader's email under their name to expose a spammer posting under several names, and gives the comment's exact time on hover. The comment fills the width the other columns leave, with its status and time aligned to its first line. Clicking a row selects it for the bulk actions, the chevron unfolds the full comment, clicking a pending comment's status approves it, and spam is tinted in danger. The same table also sets the empty state, the polling and its pause, the selection's limit, the position of the row actions and the density that other sections of this page describe:

```rust
# use app::*;
use std::time::Duration;

use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{
    Group, RecordActionsPosition, RecordClick, SortDirection, Tab, Table, TableDensity, TextColumn, VerticalAlignment,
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

## Empty states and polling

An empty list shows an empty state under a heading built from the resource's plural label, as "No comments", with a New button for users allowed to create. `.empty_state_heading(..)` swaps in another heading, `.empty_state_description(..)` adds a sentence beneath it, and `.empty_state_icon(..)` picks its icon, all of which the moderation queue uses. When the list is empty because of a search or a filter, the table instead reports that nothing matches, as "No comments match", and offers Reset.

`.empty_state_action::<SyncPartnerFeed>()` offers one of the list page's [header actions](actions.md#listing-a-resources-actions) beside the New button, to a user who may run it, as the way to fill an empty list: The Forge's empty posts list offers to sync the syndication partners' feed. The action has to be among the resource's `index_header_actions`, or the panel doesn't boot, and it runs exactly as it does from the header. `.empty_state::<C>(props)` replaces the whole empty state with a component of the application's asset module, a [render hook's](plugins.md#render-hooks) `HookComponent` with its typed props, while a search or a filter that empties the list still gets Reset.

`.poll(Duration::from_secs(30))` refreshes the list's records on that interval while the page is open, so moderators see comments arrive as they work. A refresh keeps the query and the selection, and it waits while a write, such as a save or an action run, is still in progress. A list that [scrolls infinitely](#infinite-scroll) refreshes while it shows its first page alone.

`.with_polling_toggle()` adds a Pause button above the list, which stops the refreshes for the user who presses it, and turns into Resume, which starts them again. The browser keeps the choice for each user and list, so a moderator who reads a long thread keeps the queue still on later visits too, until they resume it. The panel refuses to boot with a toggle on a table that doesn't poll.

## Rows and selection

### Opening a record

A user who may edit a record reaches its edit page from its row, and a user who may only view it reaches its View page. The row has one link, set around the value of the record's title column, the column of the resource's `record_title_attribute`, so a screen reader lists the rows' links by the records' titles alone, as "Release notes for Rust", and leaves out the description beneath. Only a column that shows on every screen, has no button of its own, renders no HTML of its own and takes its row's clicks can carry the link: one with `copyable()`, `tooltip`, `action`, `without_click()`, `visible_from`, `markdown()` or `html()` passes it on. The link then goes to the first text column able to carry it, or failing that to the first column of any kind that is able, or, when some screen drops every column, to the first column without a button of its own.

Every other part of the row leads to the same page. A click anywhere in the row's cells follows the link, and the modifier keys open it in a separate tab or window as they would on any link. The cells' own buttons and links keep their own clicks, and a click that finishes selecting some of the row's text leaves the text selected. The link itself is left out of the page's tab order, because the row is what takes the keyboard focus (see [The keyboard](#the-keyboard)); a card has no row to focus, so a card's link stays in the tab order.

Pressing the mouse button on a row already starts fetching the page behind its link, so that page is often on its way before the click completes, and a pointer that only passes over the rows fetches nothing. The row the user picked is tinted straight away, and keeps its tint while its page loads.

`.record_url(|post: &Post| ..)` sends each row to a URL that the closure gives it, relative or with the `http`, `https`, `mailto` or `tel` scheme. A row whose closure returns `None`, or a URL with any other scheme, has no link, and a URL outside the panel loads as a full page. `.open_record_url_in_new_tab()` opens every row's URL in another tab, and `.without_record_url()` gives no row a link at all, for a table whose users work through its row actions.

The list's New button, and the New button of its empty state, draw the create page's empty form at once, from the resource's schema that the browser already holds. When the server answers, it adds what the browser couldn't know, such as the header's actions, without touching anything the user typed in the meantime. After a save, "Create & create another" opens a blank form for the next record, and `.without_create_another()` takes that button off the create page.

### What a click on a row does

`.record_click(..)` decides what a click on a row does, which by default is to follow its link:

| `RecordClick` | A click on a row |
|---|---|
| `Page` | Follows the row's link, as every table does unless it says otherwise. |
| `Select` | Selects the row, or clears its selection, where the row can be selected (see [Selecting records](#selecting-records)). The moderation queue selects this way, as moderators gather comments for a bulk action. |
| `Expand` | Shows the row's [expansion](#expanding-a-row), or hides it. |
| `Preview` | Opens the record's View page in a modal, for a user who may view the record. |

With `Select`, `Expand` or `Preview`, no row has a link, so Edit or View can show inline among the row actions, as in a table `without_record_url`. Whatever the setting, a row ignores the same clicks: those on a cell's own buttons and links, those on a column `without_click()`, and those that finish selecting the row's text.

### Expanding a row

`.expand(Infolist::new().components((..)))` adds a chevron at the start of each row, or at the end of each card on a phone, that unfolds the record under its row, laid out by that [infolist](entries.md). Its entries show the record's own columns. Nothing of them loads until a row first expands: they come as an optional prop of the list's page, named by the `expand` parameter of the list's URL, so the list never fetches what nobody opens. The server reads the record inside the resource's query scope, for a user whom the resource's policy allows to list it, and leaves out every entry that its `visible_to` or `visible` hides from that user. With `.expand_single()`, expanding one row collapses the one before, which is how the moderation queue unfolds one comment at a time. A [table widget](panel.md#widgets) and a [relation manager](resources.md#relation-managers) draw the table without its expansion.

### The keyboard

All the rows together are one stop in the page's tab order, placed on the row that held the focus last, and these keys move among them:

| Key | Does |
|---|---|
| ↑, ↓ | Moves to the previous or the next row. |
| Home, End | Moves to the first or the last row. |
| Enter | Follows the row's link, as a click does. |
| Space | Selects the row, or clears its selection. |
| `x` | Selects the row, or clears its selection, from anywhere inside it, its action buttons included. |

Home, End, Enter and Space work while the focus is on the row itself. Inside a field, none of these keys does anything but type, and since they only act while the focus is among the rows, they keep working for a user who has turned single-key shortcuts off. Pressing `?` opens the shortcut sheet, which lists them under "Rows of the table", beside the row actions' own [key bindings](actions.md#key-bindings) that run on the focused row. The Forge's moderators clear the queue from the keyboard like this, approving the focused comment with `A`.

### Row actions

The rows' [actions](actions.md#record-actions) follow one layout in every table. At most one action shows inline and the rest wait in a menu, in a column that stays put while the table scrolls sideways (see [Wide tables](#wide-tables)), or at the end of each card on a phone. A slot that one row leaves empty and another row fills keeps its room on every row, so the actions stay aligned down the table. [In a table's rows](actions.md#in-a-tables-rows) says which action goes where.

### Selecting records

The table's [toolbar actions](actions.md#listing-a-resources-actions) live in the toolbar above it. An action that runs on no record, such as a [resource action](actions.md#resource-actions) or the export, runs from there just as from a page's header. A [bulk action](actions.md#bulk-actions) stays disabled there, with "Select records first.", until the user selects rows.

Rows are selected for the bulk actions through their checkboxes, and a record gets a checkbox only when one or more bulk actions allow it. A selected row takes a tint of the panel's primary color, readable in light and dark mode, and tells assistive technology that it is selected. The header's checkbox selects or clears the whole page, and shows a minus while the page is partly selected. A shift-click on a row's checkbox selects, or clears, every row from the row clicked last to this one, in the order they show: a moderator sweeps a wave of spam by ticking its first comment and shift-clicking its last.

A selection is either the rows that the user ticked, across any pages, or every record that the list matches but the rows that the user unticked since. A change of search, filter or tab empties it. From the first selected row, the [selection bar](actions.md#the-selection-bar) floats over the table, leaving the rows where they are. It stays in view at the table's top while the page scrolls, or at the screen's bottom on a phone or a touch screen. It counts the selection, as "498 of 500 comments matching are selected." once two rows are unticked from every match, offers to extend it to every record that the list matches, and shows two or three bulk actions as buttons, with any others in a "More actions" menu.

A bulk action handles 1,000 records at most, or the number set by `.max_selectable_records(500)`, and refuses a larger selection outright. The bar offers every matching record only when the list knows its total, which a table that [pages without a count](#pages-without-a-count) doesn't, and that many fit under the limit. A run sends such a selection as every match but the unticked rows, which the server resolves against the list's search, filters and tab within the resource's scope, under the same limit (see [Bulk actions](actions.md#bulk-actions)). `.select_current_page_only()` removes the offer and keeps the selection to the rows ticked page by page.

`.selectable()` gives the rows checkboxes even on a table without bulk actions, for record actions that read the selection through [`access_selected_records`](actions.md#actions-that-read-the-selection). An editor at The Forge copies a post's category onto the posts selected next to it this way.

## Read-only tables

`.read_only_when(PostPolicy::read_only)` turns the table read-only for each user whom that `#[policy]` method without a record allows, and the panel asks it again on every request. Those users still read, search, filter, sort, group and page the list and open its records, but the table withholds all of its actions from them:

- the row actions, the toolbar actions with the export among them, and the table's header actions;
- the checkboxes, which would select for bulk actions that aren't there;
- the columns' `action` buttons and the empty state's action.

The server holds to the same rule, so a hand-made request that runs one of the list's actions for such a user gets a `403`. A bulk action is refused every time; a record's action is refused unless the header of the record's edit or View page offers it; and an action that runs on no record is refused unless a page's header offers it. The record's own pages keep their actions, and the list page's header and New button answer to their own authorization. The Forge's Viewers read the posts list like this, with no buttons that would only refuse them.

## The viewer's layout

The Columns button above the table opens the column manager, where each user arranges the list for their own work without any code in the resource. Every column has a line there with:

- a checkbox that shows or hides the column, which only a `toggleable()` column enables;
- a number field for its width in pixels, between 48 and 960, which the user clears to let the column fit its content again;
- Pin, to keep the column at the table's start, right after the checkboxes and at the width it had when pinned, while the unpinned columns scroll under it;
- up and down arrows that move it among the pinned columns, or among the unpinned ones.

Compact and Comfortable, under the list, set the rows' density. Every change waits in a draft until the user presses Apply, so the table holds still between clicks, and "Reset layout" brings the draft back to the table that the resource declares. The controls are all checkboxes, buttons and number fields, which a keyboard and a screen reader work as well as a pointer.

The Columns button shows only when some column is `toggleable()`, so a table whose columns always show, such as The Forge's categories list, goes without one. The manager drops down from the button, or opens as a modal with `.column_manager_layout(ColumnManagerLayout::Modal)`, which suits a table of many columns, and `.column_manager_columns(2)` sets its list in that many columns, one to four. Rows are compact until the user picks otherwise, or comfortable with `.density(TableDensity::Comfortable)`, as the moderation queue starts them, for the two lines of each comment and for tapping on a phone.

The browser stores each user's layout per panel and resource, so it survives reloads and later visits until the user logs out, and the server sees it only when the user keeps it in a [saved view](panel.md#saved-views), which applies it together with the view's query. A column that a deploy removes or renames falls out of the stored layout, and out of every saved view's, and the rest of the layout holds. A browser that stores nothing, as some private windows don't, shows the declared layout on every visit. Cards follow the layout too, showing the columns that their user shows in the user's order.

The posts list at The Forge shows what this is for: one editor pins the title to keep it in view while reading across, hides the slug and widens the stage, while each admin keeps the columns they read most at the start.
