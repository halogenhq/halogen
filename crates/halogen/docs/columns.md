# Columns and tables

- [Introduction](#introduction)
- [Available columns](#available-columns)
- [Options of every column](#options-of-every-column)
- [Text columns](#text-columns)
- [Relationship columns](#relationship-columns)
- [Icon and image columns](#icon-and-image-columns)
- [Search](#search)
- [Sorting](#sorting)
- [Pagination](#pagination)
- [Tabs](#tabs)
- [Empty states and polling](#empty-states-and-polling)
- [Rows and selection](#rows-and-selection)
  - [Opening a record](#opening-a-record)
  - [The keyboard](#the-keyboard)
  - [Row actions](#row-actions)
  - [Selecting records](#selecting-records)
- [The viewer's layout](#the-viewers-layout)

## Introduction

A resource's list page shows the table that its `table` method returns. The table holds the columns, and around them the [filters](filters.md), the tabs, the search, the sort and the pagination. `columns` takes a tuple of up to 32 columns, which may be of different kinds, or an array or a `Vec` of one kind, and each later call adds its columns after the ones before.

A column is bound to a typed column of the model, such as `Post::title`, never to a string. Its formatting options exist only for the types they suit: `date_time()` compiles on a timestamp or a date, `money("VND")` on a number and `IconColumn::boolean()` on a `bool`, and on nothing else.

The list's query lives in its URL, as `/admin/posts?search=rust&sort=-published_at&filter[stage][]=draft&page=2`, so a filtered list can be bookmarked or sent to a colleague. The server reads only what the table declares, its searchable and sortable columns, its filters and its tabs, and ignores anything else the URL holds.

The browser keeps each user's last query of each list. Coming back to the list without a query, from the sidebar or after a save or a delete, returns to it, while a list that the browser loads by its address, from a bookmark or a reload, shows what the address says. Everything the browser keeps for a user, their lists' queries, their tables' [layouts](#the-viewers-layout) and the records they opened last, is stored under their ID, so another user of the same browser never sees it, and logging out forgets all of it. `.without_query_persistence()` keeps no query for a list whose searches are private in themselves: The Forge's subscriber list is searched by readers' email addresses, which the browser forgets once staff leave the list.

While a search, a filter, a tab, a sort or a page loads, the rows on screen stay, dimmed, until the next ones replace them. The table then tells screen readers what it holds, in its pagination's summary, such as "Showing 1 to 10 of 12 results", once the records have stopped changing for half a second, so a search typed letter by letter is read once. A page of many rows paints its first 20 at once and the rest right after.

## Available columns

| Column | Shows | Options of its own |
|---|---|---|
| `TextColumn` | A column of any type | `sortable`, `searchable` (on text), `without_search_folding`, `sort_collation`, `description`, `limit`, `wrap`, `line_clamp`, `copyable`, `badge`, `color`, `colors`, `labels`, `prefix`, `suffix`, `placeholder`, `default`, `icon`, `tooltip`; on a number, `numeric(0)` and `money("VND")`; on a `Timestamp`, `civil::Date` or `civil::DateTime`, `date`, `date_time`, `time` and `since`; on a list such as `Json<Vec<String>>`, `list` and `limit_list(2)` |
| `TextColumn::relationship(Post::user, User::name)` | A column of the related record | Those of `TextColumn`; `sortable` through a `#[belongs_to]` relation only |
| `TextColumn::count(Post::comments)` | How many records are related | Those of `TextColumn` |
| `TextColumn::exists`, `sum(User::posts, Post::fee)`, `avg` | Whether any record is related, or the sum or the average of a column of the related records | Those of `TextColumn`, without `sortable` and `searchable` |
| `TextColumn::computed("name", \|subscriber: &Subscriber\| ..)` | What a closure computes from the record | Those of `TextColumn`, with `sortable_by([..])` in place of `sortable` and `searchable` |
| `IconColumn` | A column of any type, as icons | `sortable`, `icons`, `colors`; on a `bool`, `boolean`, `true_icon`, `false_icon`, `true_color`, `false_color` |
| `ImageColumn` | An image's URL or path, a list of them, or an `Option` of one | `alt` or `decorative`, one of which it requires; `sortable`, `circular`, `size`, `default_url`, `disk`, `visibility`; on a list, `stacked` and `limit` |

A column that none of these draws is a [custom column](plugins.md#custom-fields-columns-and-entries): its Rust type names it and types its props, and your asset module draws its cells, as a component of the panel's [renderer](renderers.md), a React component with `halogen-react`, or as a framework-free custom element that every renderer hosts. The Forge's venues list links each venue's coordinates to the map this way.

## Options of every column

Every kind of column takes these options:

- `label` sets the header, which is otherwise the column's name in sentence case. It takes words, or a key of the application's [catalog](panel.md#languages) for a header in the user's language, and `header_tooltip` explains the header on hover.
- `toggleable()` lets each user hide the column in the column manager, and `toggleable_hidden_by_default()` starts it hidden until they show it (see [The viewer's layout](#the-viewers-layout)).
- `alignment(Alignment::Center)` aligns the cells, `width("8rem")` fixes the column's width, and `visible_from(Breakpoint::Md)` leaves the column out on screens narrower than the breakpoint.
- `sort_nulls(Nulls::First)` puts the records without a value first in a sort (see [Sorting](#sorting)).
- `visible_when(PostPolicy::view_fee)` keeps the column for the users whom a `#[policy]` method without a record allows, and `hidden()` keeps it from everyone.

A column that a user may not see is gone from their page. Its values are taken out of the records before they are sent, and their list can't be searched, sorted or filtered by it. The Forge keeps what the magazine pays its writers away from the writers this way.

## Text columns

`TextColumn` shows its value as text, and its options decide how.

A date or a number shows as stored until an option formats it:

- `date_time`, `date` and `time` format a timestamp in the viewer's locale and the [panel's time zone](panel.md#time-zones). `since` shows how long ago the moment was, or how far ahead it is, as "3 days ago", with the full date and time on hover.
- A `civil::Date` or a `civil::DateTime` is a calendar date or a wall time without a zone, so it reads the same wherever the viewer is.
- `numeric(2)` shows a number with that many decimal places in the viewer's locale. `money("VND")` shows it as an amount of an ISO 4217 currency, with the currency's own decimal places unless `numeric` sets others; a currency that isn't three letters fails the panel's boot.
- A formatted number aligns to the end of its cell.

`badge()` shows the value as a badge, gray until `color` or `colors` gives it a color, and `labels` shows a label in place of each value. `colors` and `labels`, like an `IconColumn`'s `icons` and `colors`, take pairs of a value of the column's own type and what it shows, as `(true, Color::Success)` on a `bool` column; when two pairs name the same value, the later one wins. `halogen::Color` is `Primary`, `Gray`, `Success`, `Warning`, `Danger` or `Info`, each of which follows the panel's [brand colors](panel.md#branding-and-theme). An enum supplies all of them at once: `Stage::options()` gives the labels of an enum that implements `halogen::HasOptions`, and `Stage::colors()` and `Stage::icons()` the colors and icons of one that derives `halogen::HasColor` or `HasIcon` (see [Choices](fields.md#choices)), so a stage looks the same in the form, the list and the View page.

The other options shape the cell:

- `description(Post::excerpt)` shows another column of the record under the value.
- `limit(60)` cuts a long text after that many characters and shows all of it on hover. `wrap()` lets the text run onto more lines, and `line_clamp(2)` wraps it and stops after that many.
- `prefix` and `suffix` put text before and after the value, `icon` puts an icon before it, and `tooltip` explains each cell on hover or focus.
- `copyable()` adds a button that copies the value, as The Forge's editors copy a tag's hashtag into a social post. A copyable cell holds its button, so it isn't part of the row's link.
- `placeholder("Uncategorized")` fills an empty cell with muted text, while `default(0)` replaces an empty value with one of the column's type, which the column formats as it does the others.
- A list's items show separated by commas, or one per line with `list()`, and `limit_list(2)` shows that many of them and counts the rest.

The Forge's posts list is its widest table. It colors each post's stage, names its author and category, and shows its fee to the admins alone. Its rows can be selected for "Copy category to selected" (see [Selecting records](#selecting-records)), and its column manager opens as a modal that lists the columns in two columns (see [The viewer's layout](#the-viewers-layout)):

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Alignment, Breakpoint, ColumnManagerLayout, IconColumn, Table, TextColumn};
use halogen::{HasColor, HasOptions};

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
                    .sortable()
                    .searchable(),
                TextColumn::new(Post::slug).toggleable(),
                TextColumn::new(Post::stage)
                    .badge()
                    .labels(Stage::options())
                    .colors(Stage::colors())
                    .toggleable(),
                TextColumn::relationship(Post::user, User::name).label("Author").sortable().searchable(),
                TextColumn::relationship(Post::category, Category::name)
                    .label("Category")
                    .placeholder("Uncategorized"),
                IconColumn::new(Post::published).boolean().alignment(Alignment::Center),
                TextColumn::new(Post::published_at).date_time().sortable(),
            ))
            .columns((
                TextColumn::new(Post::reading_time)
                    .numeric(0)
                    .suffix(" min")
                    .visible_from(Breakpoint::Md)
                    .toggleable_hidden_by_default(),
                // Staff writers' posts carry no fee, and show ₫0. Only admins see pay.
                TextColumn::new(Post::fee).money("VND").default(0).visible_when(PostPolicy::view_fee),
                TextColumn::count(Post::comments).label("Comments").numeric(0),
            ))
            .selectable()
            .column_manager_layout(ColumnManagerLayout::Modal)
            .column_manager_columns(2)
    }
}
# fn main() {}
```

## Relationship columns

`TextColumn::relationship(Post::user, User::name)` reaches through a relation and shows a column of the related record, or nothing when there is none. It is searchable through any relation, and sortable only through a `#[belongs_to]` relation, whose foreign key sits on the record itself; the panel refuses to boot when a column through any other relation is sortable.

Four constructors sum up the records of a relation that relates many:

- `count(Post::comments)` counts them, and can be sorted.
- `exists` shows whether there are any.
- `sum` totals one of their columns, and shows 0 when there are none.
- `avg` averages one of their columns, and stays empty when none of them has a value.

`exists`, `sum` and `avg` can be neither sorted nor searched. A page's related records, or their aggregates, load in one more query for all of the page's rows, never in a query per row. The Forge's staff list sums up each writer's work:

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
        table.columns((
            TextColumn::new(User::name).sortable().searchable(),
            TextColumn::count(User::posts).label("Posts").sortable(),
            TextColumn::sum(User::posts, Post::fee)
                .label("Fees")
                .money("VND")
                .header_tooltip("What the magazine paid for their posts")
                .visible_when(PostPolicy::view_fee),
            TextColumn::avg(User::posts, Post::reading_time)
                .label("Average reading time")
                .numeric(1)
                .suffix(" min")
                .toggleable(),
        ))
    }
}
# fn main() {}
```

## Icon and image columns

`IconColumn` draws an icon for each value: `icons` picks each value's icon and `colors` its color. An icon is one of lucide's, such as `Icon::MapPin`, or one that the application's asset module registers, named as `Icon::custom("forge-anvil")` (see [Icons](panel.md#icons)), and a value without an icon shows nothing. On a `bool` column, `boolean()` draws `true` as a check in the success color and `false` as a cross in the danger color. `true_icon`, `false_icon`, `true_color` and `false_color` change either side, and each of them makes the column boolean.

`ImageColumn` shows the image at the URL that the column holds or, with `disk`, at a path on that disk, such as the path that a `FileUpload` stores:

- The disk named `public` serves its files by their public URLs. Any other disk serves them by signed URLs that last 30 minutes, issued only for the records that the user may view, and `visibility` chooses one or the other explicitly.
- An image column compiles only once it says what its images are for. `alt` gives the text that screen readers read in their place, and `decorative()` marks them as adding nothing that the row doesn't already say.
- `circular()` crops the images to circles, `size` sets their height in pixels, 40 unless set, and `default_url` shows an image for a record without one.
- A list of images shows them side by side, `stacked()` overlaps them, and `limit(3)` shows the first ones and how many more there are.

A meetup's row tells whether it happens online or at a venue, and a venue's row shows its photos:

```rust
# use app::*;
use halogen::form::{FileVisibility, Form, TextInput};
use halogen::table::{IconColumn, ImageColumn, Table, TextColumn};
use halogen::{Color, Icon};

use crate::models::{Meetup, MeetupPolicy, Venue, VenuePolicy};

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
            TextColumn::new(Meetup::languages).list().limit_list(2),
            TextColumn::exists(Meetup::agenda_items).label("Agenda"),
        ))
    }
}

#[halogen::resource(model = Venue, policy = VenuePolicy, record_title_attribute = Venue::name)]
impl VenueResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((TextInput::new(Venue::name).required(),))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((
            ImageColumn::new(Venue::photos)
                .decorative()
                .disk("public")
                .visibility(FileVisibility::Public)
                .stacked()
                .limit(3),
            TextColumn::new(Venue::name).sortable().searchable(),
        ))
    }
}
# fn main() {}
```

## Search

The list shows a search box once a column is searchable, and none otherwise. A text column becomes searchable with its own `searchable()`. The table's `.searchable((Post::id, Post::slug))` adds columns of any type to the search, whether or not the table shows them: a text column matches the words it contains, and any other column matches a word that parses as its type and equals its value, so `42` finds the post whose ID is 42.

The search splits the user's text into words, and a record matches when each word, or each `"quoted phrase"`, appears in one of the searchable columns: "rust release" finds "Release notes for Rust". `.split_search_terms(false)` looks for the whole text instead, which suits The Forge's moderators, who paste in an exact spam phrase. The server keeps the first 1,000 characters of a search, and looks for a text of more than 50 words as a whole.

A search ignores case and accents, so "pho" and "PHỞ" both find "Phở", and "huong" finds the posts of Trần Thị Hương through the author column. Each database does this its own way:

- **PostgreSQL** uses the `unaccent` extension, which one of the application's migrations creates:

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

- **MySQL and MariaDB** compare with a collation that ignores accents and case, `utf8mb4_0900_ai_ci` on MySQL and `utf8mb4_uca1400_ai_ci` on MariaDB.
- **SQLite** folds the case of ASCII letters alone, as its `LIKE` does, so "pho" finds "Pho" but neither "Phở" nor "PHỞ": laravel-rust offers no way to fold Unicode text on SQLite's connections.

`without_search_folding()` makes a text column match exactly, case and accents included. The Forge's old links are paths, so their list searches them this way:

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

A click on the header of a `sortable()` column sorts the list by it. The URL spells the sort as `sort=title`, or `sort=-title` for descending order. `.default_sort(Comment::created_at, SortDirection::Desc)` sorts a list whose URL names no sort, with the arrow in that column's header, and allows the sort whether or not the column is `sortable()`. A computed column has no database column of its own, so `sortable_by([Subscriber::first_name, Subscriber::email])` names the model columns that it sorts by, one after the other; a second call adds tie-breakers of another type.

Two rules hold for each column that a sort orders by, those of `sortable_by` and `default_sort` included, on every database:

- Records without a value come last, in either direction. The Forge's drafts have no publication date, so they follow the published posts however the list is sorted by Published at. `sort_nulls(Nulls::First)` brings them to the top instead, as the newsletter lists its unscheduled issues before the scheduled ones.
- Text sorts alphabetically, upper and lower case together: by the database's collation on PostgreSQL, MySQL and MariaDB, which orders a UTF-8 database by language, and by `NOCASE` on SQLite, which folds ASCII letters only. `sort_collation(Collation::Binary)` sorts a text column by code point instead, upper case first, as paths and codes need.

A cursor-paginated table compares the stored values of its sorted columns, so its text keeps the database's own order.

## Pagination

A table pages by number and shows how many records it holds. Users choose 10, 25, 50 or 100 rows a page. `.paginated([25, 50, 100])` sets the sizes on offer, and a request for any other size gets the default, which `.default_pagination_page_option(50)` sets and which is the first size on offer otherwise. No page holds more than 100 rows.

Counting a large table's records takes time, which two modes save:

- `.simple_paginate()` offers previous and next only, and fetches one record more than the page shows to tell whether another page follows.
- `.cursor_paginate()` offers previous and next only too, and pages after a cursor rather than an offset, so deep pages stay fast. A cursor holds the values of the sorted columns, which can't be `NULL`, so a cursor-paginated table may sort only by columns that never hold `NULL`, those of `sortable_by` and `default_sort` included, and never by a `count`. The panel refuses to boot otherwise, and names the sort and the column.

The Forge's subscriber list is long, so it pages after a cursor. Not every reader gives a last name, so the name column sorts by first name, then by email address, which every reader has, and the list keeps no query, since staff search it by readers' addresses:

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

`.tabs([..])` puts tabs above the list. The URL names the open tab, as `?tab=pending`, and the first tab is open while it names none. `Tab::new("pending")` is labelled "Pending" from its name, unless `label` gives other words or a catalog key, and `icon` puts an icon before the label. `filter(Comment::status, CommentStatus::Pending)` keeps the records whose column equals the value, or is `NULL` when the value is `None`, and each further `filter` narrows the tab, so a record must match them all. `badge_count()` shows how many records the tab holds, which only a table that pages by number counts.

The Forge's moderation queue has a tab for each status of a comment and shows the newest comments first. The same table sets the empty state, the polling, the selection, the rows and their density that the sections below describe:

```rust
# use app::*;
use std::time::Duration;

use halogen::form::{Form, TextInput};
use halogen::table::{SortDirection, Tab, Table, TableDensity, TextColumn};
use halogen::Icon;

use crate::models::{Comment, CommentPolicy, CommentStatus};

#[halogen::resource(model = Comment, policy = CommentPolicy, record_title_attribute = Comment::author_name)]
impl CommentResource {
    fn form(form: Form<Comment>) -> Form<Comment> {
        form.components((TextInput::new(Comment::author_name).required(),))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table
            .columns((
                TextColumn::new(Comment::author_name).label("Author").searchable(),
                TextColumn::new(Comment::body)
                    .searchable()
                    .line_clamp(2)
                    .tooltip("Edit the comment to read all of it."),
                TextColumn::new(Comment::created_at).label("Received").since().sortable(),
            ))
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
            .without_record_url()
            .density(TableDensity::Comfortable)
    }
}
# fn main() {}
```

## Empty states and polling

A list without any record shows an empty state headed by the resource's plural label, as "No comments", with a New button for a user who may create a record. `.empty_state_heading(..)` replaces the heading, `.empty_state_description(..)` adds a line under it and `.empty_state_icon(..)` sets its icon, as the moderation queue's do. When a search or a filter is what empties the list, the table says that no records match, as "No comments match", and offers Reset instead.

`.poll(Duration::from_secs(30))` reloads the list's records at that interval while the page is open, so incoming comments reach the moderators as they work. A reload keeps the query and the selection, and polling pauses while a write, such as a save or an action's run, is on its way.

## Rows and selection

### Opening a record

A row opens its record's edit page, or its View page for a user who may only view the record. Its link spans each cell, while the row itself takes the keyboard's focus (see [The keyboard](#the-keyboard)). A row prefetches the page behind its link when the mouse button goes down on it, so the page is often on its way before the click completes, and a pointer sweeping across the rows fetches nothing. The chosen row is tinted at once and stays so while its page loads.

`.record_url(|post: &Post| ..)` links each row to a URL of your own, which may be relative or use `http`, `https`, `mailto` or `tel`. A row whose URL is `None`, or has any other scheme, isn't a link, and a URL outside the panel opens with a full page load. `.without_record_url()` leaves every row unlinked, as the moderation queue does, since its moderators work through the row actions.

The list's New button, and the empty state's, paint the create page's empty form at once, from the resource's schema that the browser already holds. The server's answer adds the rest, such as the header's actions, without touching what the user has typed meanwhile. The create page offers "Create & create another", which saves and opens a blank form, unless the table sets `.without_create_another()`.

### The keyboard

The rows take a single stop in the page's tab order, on the row that last had the focus, and the keyboard works along them:

| Key | Does |
|---|---|
| ↑, ↓ | Moves to the previous or the next row. |
| Home, End | Moves to the first or the last row. |
| Enter | Follows the row's link, as a click does. |
| Space | Selects the row, or clears its selection. |
| `x` | Selects the row, or clears its selection, from anywhere in it, such as its action buttons. |

Home, End, Enter and Space act while the row itself has the focus. None of the keys acts in a field, which keeps them for typing, and they act only while the focus is in the rows, so they stay on when the user turns single-key shortcuts off. The shortcut sheet that `?` opens lists them under "Rows of the table", with the row actions' own [key bindings](actions.md#key-bindings), which run on the focused row. The Forge's moderators work through the queue this way, approving the focused comment with `A`.

### Row actions

Every table lays its rows' [actions](actions.md#record-actions) out alike: one action at most inline, and the others in a menu at the row's end. A slot that one row leaves empty keeps its room when another row fills it, so the actions line up down the table. [In a table's rows](actions.md#in-a-tables-rows) says which action takes which place.

### Selecting records

Above the table, the toolbar holds the table's [toolbar actions](actions.md#listing-a-resources-actions). An action that runs on no record, such as a [resource action](actions.md#resource-actions) or the export, runs from it as it does from a page's header, and a [bulk action](actions.md#bulk-actions) waits there, disabled with "Select records first.", until rows are selected.

The rows' checkboxes select records for the bulk actions, and only a record that allows one of them shows a checkbox. A selection holds rows of any page that the user ticked, or every record that the list matches; changing the search, a filter or the tab clears it, and clearing any row of an "all matching" selection leaves it. Once a row is selected, the [selection bar](actions.md#the-selection-bar) floats over the table, without moving its rows: it stays in view at the top of the table as the page scrolls, and sits at the bottom of the screen on a phone or a touch screen. It counts the selection, offers to select every record that the list matches, and shows two or three bulk actions as buttons, with the rest in a "More actions" menu.

A bulk action runs on 1,000 records at most, or on the number that `.max_selectable_records(500)` sets, and on none when the selection holds more, so the bar offers every matching record only when they fit that limit. `.select_current_page_only()` takes the offer away, so a selection holds only the rows that the user ticked page by page. That suits a cursor-paginated table, which has no total to select.

`.selectable()` shows the checkboxes on a table whose records no bulk action selects, for the record actions that read the selection with [`access_selected_records`](actions.md#actions-that-read-the-selection), as an editor copies a post's category to the posts selected beside it.

## The viewer's layout

The column manager, behind the Columns button above the table, lets each user lay the list out for their own work, without any code in the resource. Its list names every column, and for each one:

- a checkbox shows or hides a `toggleable()` column, and is disabled on the others;
- a field gives the column a width in pixels, from 48 to 960, and an empty field lets the column fit its content again;
- Pin keeps the column at the start of the table, after the selection checkboxes, while the rest scroll sideways under it, at the width it had when it was pinned;
- the arrows move the column up or down, among the pinned columns or among the others.

Under the list, Compact and Comfortable choose the rows' density. The changes wait in a draft until Apply, so the table doesn't shift at each click, and "Reset layout" returns the draft to the table as the resource declares it. Every control is a checkbox, a button or a number field, so a keyboard and a screen reader change the layout as well as a pointer does.

The Columns button shows once a column is `toggleable()`, so a table whose columns all stay in view, as The Forge's categories list, has none. The manager opens as a dropdown, or with `.column_manager_layout(ColumnManagerLayout::Modal)` as a modal, which suits a table of many columns, and `.column_manager_columns(2)` lists the columns in that many columns, from one to four. `.density(TableDensity::Comfortable)` starts the rows with the room of the comfortable density until the user chooses, as the moderation queue does for each comment's two lines and for a tap on a phone; the rows start compact otherwise.

The browser keeps each user's layout per panel and resource, so it lasts across reloads and later visits until they log out, and it never reaches the server. After a deploy that removes or renames a column, the column drops out of the stored layout and the rest of it stays. A browser that keeps no storage, as some private windows don't, shows the declared layout on each visit.

On The Forge's posts list, an editor pins the title to keep it in view while reading across, hides the slug and widens the stage, and each of the newsroom's admins keeps the columns they read most at the start.
