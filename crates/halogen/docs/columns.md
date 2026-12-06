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

The `table` method of a resource returns the table that its list page shows: the columns, and around them the [filters](filters.md), the tabs, the search, the sort and the pagination. `columns` accepts a tuple of up to 32 columns, which may mix kinds, or an array or a `Vec` of columns of one kind. Each further call appends its columns after the earlier ones.

Each column is bound to a typed column of the model, such as `Post::title`, and never to a string. A formatting option exists only on the types it suits, so `date_time()` compiles on a timestamp or a date, `money("VND")` on a number and `IconColumn::boolean()` on a `bool`, and on nothing else.

The list's query is part of its URL, as in `/admin/posts?search=rust&sort=-published_at&filter[stage][]=draft&page=2`, so a filtered list can be bookmarked or shared with a colleague. The server reads from the URL only what the table declares, meaning its searchable and sortable columns, its filters and its tabs, and ignores the rest.

The browser remembers the last query of every list for each user. Returning to a list without a query, from the sidebar or after a save or a delete, brings that query back, whereas a list opened by its address, from a bookmark or a reload, shows what the address says. Everything the browser keeps for a user is stored under their ID: the queries of their lists, the [layouts](#the-viewers-layout) of their tables and the records they opened last. Another user of the same browser never sees it, and logging out clears all of it. `.without_query_persistence()` keeps no query for a list whose searches are private in themselves. Staff search The Forge's subscriber list by readers' email addresses, so the browser forgets those searches once they leave the list.

While a search, a filter, a tab, a sort or another page loads, the rows already on screen stay in place, dimmed, until the next ones replace them. Once the records have stopped changing for half a second, the table tells screen readers what it holds through its pagination's summary, such as "Showing 1 to 10 of 12 results", so a search typed letter by letter is announced only once. On a page of many rows, the first 20 paint at once and the others right after.

## Available columns

| Column | Shows | Options of its own |
|---|---|---|
| `TextColumn` | A column of any type | `sortable`, `searchable` (on text), `without_search_folding`, `sort_collation`, `description`, `limit`, `wrap`, `line_clamp`, `copyable`, `badge`, `color`, `colors`, `labels`, `prefix`, `suffix`, `placeholder`, `default`, `icon`, `tooltip`; on a number, `numeric(0)` and `money("VND")`; on a `Timestamp`, `civil::Date` or `civil::DateTime`, `date`, `date_time`, `time` and `since`; on a list such as `Json<Vec<String>>`, `list` and `limit_list(2)` |
| `TextColumn::relationship(Post::user, User::name)` | A column of the related record | Those of `TextColumn`; `sortable` only through a `#[belongs_to]` relation |
| `TextColumn::count(Post::comments)` | The number of related records | Those of `TextColumn` |
| `TextColumn::exists`, `sum(User::posts, Post::fee)`, `avg` | Whether there is any related record, as Yes or No, or the sum or the average of a column of the related records | Those of `TextColumn`, except `sortable` and `searchable` |
| `TextColumn::computed("name", \|subscriber: &Subscriber\| ..)` | A value that a closure computes from the record | Those of `TextColumn`, with `sortable_by([..])` in place of `sortable` and `searchable` |
| `IconColumn` | A column of any type, drawn as icons | `sortable`, `icons`, `colors`; on a `bool`, `boolean`, `true_icon`, `false_icon`, `true_color`, `false_color` |
| `IconColumn::exists(Meetup::agenda_items)` | Whether there is any related record, as a check or a cross | Those of a boolean `IconColumn`, except `sortable` |
| `ImageColumn` | The URL or path of an image, a list of them, or an `Option` of one | `alt` or `decorative`, one of which is required; `sortable`, `circular`, `size`, `default_url`, `disk`, `visibility`; on a list, `stacked` and `limit` |

For cells that none of these can draw, write a [custom column](plugins.md#custom-fields-columns-and-entries). Its Rust type names the component and types its props, and your asset module draws the cells, either as a component of the panel's [renderer](renderers.md), which with `halogen-react` is a React component, or as a custom element, which needs no framework and runs under every renderer. The Forge's venues list uses one to link each venue's coordinates to the map.

## Options of every column

All kinds of column accept these options:

- `label` sets the header, which otherwise is the column's name in sentence case. It takes plain words, or a key of the application's [catalog](panel.md#languages) for a header in the user's language.
- `header_tooltip` puts a help button beside the header, named by its explanation. The explanation shows while the pointer rests on the button or the keyboard focuses it, and a press opens and closes it, so it reads on a touch screen as well, which has no hover.
- `toggleable()` lets each user hide the column from the column manager, and `toggleable_hidden_by_default()` keeps it hidden until a user shows it (see [The viewer's layout](#the-viewers-layout)).
- `alignment(Alignment::Center)` aligns the cells, `width("8rem")` fixes the column's width, and `visible_from(Breakpoint::Md)` drops the column on screens narrower than that breakpoint.
- `sort_nulls(Nulls::First)` sorts the records that have no value ahead of the others (see [Sorting](#sorting)).
- `visible_when(PostPolicy::view_fee)` keeps the column for the users whom a `#[policy]` method without a record allows, and `hidden()` hides it from everyone.

A column hidden from a user is gone from their page entirely: its values are removed from the records before they are sent, and the user's list can be neither searched, sorted nor filtered by it. That is how The Forge keeps what the magazine pays its writers away from the writers.

## Text columns

A `TextColumn` shows its value as text, and its options shape that text.

Booleans, dates and numbers show as follows:

- A `bool` shows as Yes or No in the viewer's language, unless `labels` names its values.
- `date_time`, `date` and `time` format a timestamp in the viewer's locale and in the [panel's time zone](panel.md#time-zones). `since` shows how long ago the moment was or how far off it is, as in "3 days ago", with the full date and time on hover. A timestamp without one of these options shows as stored.
- A `civil::Date` or `civil::DateTime` holds a calendar date or a wall time with no zone attached, so it reads the same wherever the viewer is.
- `numeric(2)` shows a number with that many decimal places, in the viewer's locale. `money("VND")` shows it as an amount of an ISO 4217 currency, with the currency's own number of decimal places unless `numeric` sets another. A currency code that isn't three letters fails the panel's boot. A number without one of these options shows as stored.
- Once formatted, a number sits at the end of its cell.

`badge()` draws the value as a badge, gray until `color` or `colors` gives it a color, and `labels` shows a label in place of each value. `colors` and `labels`, like the `icons` and `colors` of an `IconColumn`, take pairs of a value of the column's own type and what to show for it, as in `(true, Color::Success)` on a `bool` column; when two pairs name the same value, the later pair wins. `halogen::Color` is one of `Primary`, `Gray`, `Success`, `Warning`, `Danger` and `Info`, and each follows the panel's [brand colors](panel.md#branding-and-theme).

An enum can supply all of these at once. `Stage::options()` returns the labels of an enum that implements `halogen::HasOptions`, and `Stage::colors()` and `Stage::icons()` the colors and icons of an enum that derives `halogen::HasColor` or `HasIcon` (see [Choices](fields.md#choices)), so a stage looks the same in the form, the list and the View page.

The remaining options shape the cell:

- `description(Post::excerpt)` adds another column of the record under the value.
- `limit(60)` cuts a long text after that many characters and shows the whole of it on hover. `wrap()` lets the text run over several lines, and `line_clamp(2)` wraps it but stops after that many lines.
- `prefix` and `suffix` add text before and after the value, `icon` puts an icon in front of it, and `tooltip` explains each cell on hover or focus of a button around the value.
- `copyable()` adds a button that copies the value, which The Forge's editors use to copy a tag's hashtag into a social post.
- `placeholder("Uncategorized")` fills an empty cell with muted text. `default(0)` instead replaces an empty value with a value of the column's type, which the column then formats like any other.
- A list shows its items separated by commas, or one per line with `list()`, and `limit_list(2)` shows that many items and counts the rest.

The buttons of `tooltip` and `copyable()` are the cell's own, so a column with either never holds its row's link (see [Opening a record](#opening-a-record)).

The posts list is The Forge's widest table. It colors each post's stage, names its author and its category, and shows its fee to admins alone. Its rows can be selected for "Copy category to selected" (see [Selecting records](#selecting-records)), and its column manager opens as a modal that lists the columns side by side in two columns (see [The viewer's layout](#the-viewers-layout)):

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

`TextColumn::relationship(Post::user, User::name)` follows a relation and shows a column of the related record, or nothing when there is no related record. It can be searched through any relation, but sorted only through a `#[belongs_to]` relation, whose foreign key is on the record itself. A sortable column through any other kind of relation stops the panel from booting.

For a relation to many records, these constructors summarize the related records:

- `TextColumn::count(Post::comments)` counts them, and is the only one that can be sorted.
- `TextColumn::exists` says whether there is at least one, as Yes or No in the viewer's language, and `IconColumn::exists` says it with a check or a cross, which `true_icon`, `false_icon`, `true_color` and `false_color` change.
- `TextColumn::sum` adds up one of their columns, and shows 0 when there are none.
- `TextColumn::avg` takes the average of one of their columns, and stays empty when none of them has a value.

None of `exists`, `sum` and `avg` can be sorted or searched. The related records of a page, or their aggregates, load in one extra query for all of the page's rows together, never in one query per row. The Forge's staff list summarizes each writer's work this way, and explains under the Fees header what the sum covers:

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

An `IconColumn` draws an icon for each value, choosing it with `icons` and its color with `colors`; a value that has no icon shows nothing. The icon is either one of lucide's, such as `Icon::MapPin`, or one that the application's asset module registers and that the column names as `Icon::custom("forge-anvil")` (see [Icons](panel.md#icons)). On a `bool` column, `boolean()` draws `true` as a check in the success color and `false` as a cross in the danger color, which screen readers name Yes and No in the viewer's language. `true_icon`, `false_icon`, `true_color` and `false_color` change either side, and any one of them makes the column boolean. `IconColumn::exists` draws whether a record has any related record the same way (see [Relationship columns](#relationship-columns)).

An `ImageColumn` shows the image at the URL that the column holds or, with `disk`, at a path on that disk, such as the path where a `FileUpload` stored a file:

- The disk named `public` serves its files at their public URLs. Every other disk serves them at signed URLs that last 30 minutes, issued only for the records that the user may view. `visibility` picks one or the other explicitly.
- An image column only compiles once it says what its images are for. `alt` gives the text that screen readers read instead of the image, and `decorative()` marks images that add nothing the rest of the row doesn't already say.
- `circular()` crops the images into circles, `size` sets their height in pixels, 40 by default, and `default_url` shows a fallback image for a record that has none.
- A list of images shows them side by side; `stacked()` overlaps them, and `limit(3)` shows the first few and a count of the others.

A meetup's row says whether it takes place online or at a venue, and whether its agenda is drafted yet, and a venue's row shows its photos:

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
            IconColumn::exists(Meetup::agenda_items).label("Agenda"),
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

A list has a search box as soon as one of its columns is searchable, and none before. A text column becomes searchable through its own `searchable()`. The table's `.searchable((Post::id, Post::slug))` adds columns of any type to the search, whether or not the table shows them. A text column matches the words it contains; any other column matches a word that parses as the column's type and equals its value, so `42` finds the post with the ID 42.

The search splits what the user types into words, and a record matches when every word, or every `"quoted phrase"`, appears in one of the searchable columns, so "rust release" finds "Release notes for Rust". `.split_search_terms(false)` searches for the whole text at once instead, which suits The Forge's moderators, who paste in an exact phrase of spam. The server keeps only the first 1,000 characters of a search, and searches for a text of more than 50 words as a whole.

A search ignores case and accents: "pho" and "PHỞ" both find "Phở", and "huong" finds the posts of Trần Thị Hương through the author column. Each database gets there its own way:

- **PostgreSQL** uses the `unaccent` extension, which a migration of the application creates:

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

- **MySQL and MariaDB** compare through a collation that ignores both accents and case: `utf8mb4_0900_ai_ci` on MySQL, and `utf8mb4_uca1400_ai_ci` on MariaDB.
- **SQLite** folds the case of ASCII letters only, as its `LIKE` does, so "pho" finds "Pho" but neither "Phở" nor "PHỞ", because laravel-rust has no way to fold Unicode text on SQLite's connections.

`without_search_folding()` makes a text column match exactly, case and accents included. The Forge's old links are paths, and their list searches them that way:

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

Clicking the header of a `sortable()` column sorts the list by that column, and the URL records it as `sort=title`, or `sort=-title` in descending order. `.default_sort(Comment::created_at, SortDirection::Desc)` sorts a list whose URL asks for no sort, showing the arrow in that column's header, and allows that sort whether or not the column is `sortable()`. A computed column has no database column behind it, so `sortable_by([Subscriber::first_name, Subscriber::email])` names the model columns that it sorts by, in turn; a second call adds tie-breakers of another type.

On every database, two rules apply to each column that a sort orders by, including those of `sortable_by` and `default_sort`:

- Records without a value come last, whichever the direction. The Forge's drafts have no publication date, so they come after the published posts however the list is sorted by Published at. `sort_nulls(Nulls::First)` brings them to the top instead, as the newsletter does to list its unscheduled issues ahead of the scheduled ones.
- Text sorts alphabetically, with upper and lower case together. PostgreSQL, MySQL and MariaDB sort by the database's collation, which for a UTF-8 database follows the language; SQLite sorts by `NOCASE`, which folds ASCII letters only. `sort_collation(Collation::Binary)` sorts a text column by code point instead, upper case first, which paths and codes need.

A cursor-paginated table compares the stored values of the columns it sorts by, so its text keeps the database's own order.

## Pagination

By default, a table pages by number and shows how many records it holds. Users pick 10, 25, 50 or 100 rows a page. `.paginated([25, 50, 100])` sets the sizes on offer, and a request for any other size gets the default size, which `.default_pagination_page_option(50)` sets and which otherwise is the first size on offer. A page never holds more than 100 rows.

Counting the records of a large table is slow, and two modes avoid it:

- `.simple_paginate()` offers only previous and next, and fetches one record more than the page shows to learn whether another page follows.
- `.cursor_paginate()` also offers only previous and next, and pages after a cursor instead of an offset, so deep pages stay fast. A cursor holds the values of the sorted columns, which can't be `NULL`, so a cursor-paginated table may sort only by columns that never hold `NULL`, those of `sortable_by` and `default_sort` included, and never by a `count`. Any other sort stops the panel from booting, with an error that names the sort and the column.

The Forge's subscriber list is long, so it pages after a cursor. Not every reader gives a last name, so the name column sorts by first name and then by email address, which every reader has. The list keeps no query, since staff search it by readers' addresses:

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

`.tabs([..])` adds tabs above the list. The URL names the open tab, as in `?tab=pending`, and the first tab is open when it names none. `Tab::new("pending")` takes its label, "Pending", from its name, unless `label` gives other words or a catalog key, and `icon` puts an icon in front of the label.

`filter(Comment::status, CommentStatus::Pending)` keeps the records whose column equals the value, or is `NULL` when the value is `None`. Each further `filter` narrows the tab, so a record must match all of them. `badge_count()` shows how many records the tab holds, which only a table that pages by number counts.

The Forge's moderation queue has one tab for each status of a comment and lists the newest comments first. The same table also sets the empty state, the polling, the selection, the rows and the density that the sections below describe:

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

A list with no records at all shows an empty state, headed by the resource's plural label, as in "No comments", with a New button for a user who may create a record. `.empty_state_heading(..)` replaces the heading, `.empty_state_description(..)` adds a line beneath it, and `.empty_state_icon(..)` sets its icon, as the moderation queue does. When a search or a filter is what empties the list, the table says instead that no records match, as in "No comments match", and offers Reset.

`.poll(Duration::from_secs(30))` reloads the list's records at that interval for as long as the page stays open, so incoming comments reach the moderators while they work. A reload keeps the query and the selection, and polling pauses while a write, such as a save or an action's run, is in flight.

## Rows and selection

### Opening a record

A row opens the edit page of its record, or its View page for a user who may only view the record. Each row holds one link, around the value of its record's title column, the column of the resource's `record_title_attribute`, so a screen reader lists each row's link by its record's title alone, as "Release notes for Rust", without the description under it. When the table doesn't show that column, the link goes in the first text column, or else the first column, that shows on every screen and holds no button of its own, since a cell with `copyable()` or `tooltip` can't hold a link.

The rest of the row leads to the same page. A click anywhere else in the row's cells follows the link, with the modifier keys that open it in a new tab or window, while the cell's own buttons and links keep their clicks, and a click that ends a selection of the row's text leaves the text selected. The link is out of the page's tab order, since the row itself takes the keyboard focus (see [The keyboard](#the-keyboard)).

The row starts fetching the page behind its link as soon as the mouse button goes down on it, so the page is often under way before the click completes, while a pointer that merely sweeps across the rows fetches nothing. The chosen row is tinted at once and stays tinted while its page loads.

`.record_url(|post: &Post| ..)` points each row at a URL of your own, either relative or with the `http`, `https`, `mailto` or `tel` scheme. A row whose URL is `None`, or has any other scheme, isn't a link, and a URL outside the panel opens with a full page load. `.without_record_url()` leaves every row without a link, which suits the moderation queue, whose moderators work through the row actions.

The New button of the list, and the one in its empty state, paint the empty form of the create page at once, from the resource's schema that the browser already holds. When the server answers, it adds the rest, such as the header's actions, and leaves alone whatever the user has typed in the meantime. The create page offers "Create & create another", which saves and opens a blank form, unless the table sets `.without_create_another()`.

### The keyboard

The rows take a single stop in the page's tab order, on whichever row had the focus last, and the keyboard moves among them:

| Key | Does |
|---|---|
| ↑, ↓ | Moves to the previous or the next row. |
| Home, End | Moves to the first or the last row. |
| Enter | Follows the row's link, as a click does. |
| Space | Selects the row, or clears its selection. |
| `x` | Selects the row, or clears its selection, from anywhere inside it, its action buttons included. |

Home, End, Enter and Space work while the row itself has the focus. None of these keys acts inside a field, where they are left for typing, and since they act only while the focus is in the rows, they stay on even when the user turns single-key shortcuts off. The shortcut sheet that `?` opens lists them under "Rows of the table", next to the row actions' own [key bindings](actions.md#key-bindings), which run on the focused row. The Forge's moderators work through the queue like this, approving the focused comment with `A`.

### Row actions

Every table arranges its rows' [actions](actions.md#record-actions) the same way: at most one action inline, and the others in a menu at the end of the row. When one row leaves a slot empty and another fills it, the empty slot keeps its room, so the actions line up from row to row. [In a table's rows](actions.md#in-a-tables-rows) explains which action goes where.

### Selecting records

The toolbar above the table holds the table's [toolbar actions](actions.md#listing-a-resources-actions). An action that runs on no record, such as a [resource action](actions.md#resource-actions) or the export, runs from the toolbar as it would from a page's header. A [bulk action](actions.md#bulk-actions) waits there, disabled with "Select records first.", until some rows are selected.

The rows' checkboxes select records for the bulk actions, and a record shows a checkbox only when at least one of them allows it. A selection holds the rows that the user ticked, on any page, or every record that the list matches. Changing the search, a filter or the tab clears it, and unticking any row of an "all matching" selection turns it back into a selection of the rows still ticked. As soon as a row is selected, the [selection bar](actions.md#the-selection-bar) floats over the table without pushing its rows aside. It stays in view at the top of the table as the page scrolls, and at the bottom of the screen on a phone or a touch screen. It counts the selection, offers to select every record that the list matches, and shows two or three bulk actions as buttons, with the others in a "More actions" menu.

A bulk action runs on at most 1,000 records, or on the number that `.max_selectable_records(500)` sets, and on none at all when the selection holds more, so the bar offers every matching record only when they fit within that limit. `.select_current_page_only()` removes the offer, so a selection holds only the rows that the user ticked, page by page, which suits a cursor-paginated table, since it has no total to select.

`.selectable()` shows the checkboxes on a table that has no bulk action, for record actions that read the selection with [`access_selected_records`](actions.md#actions-that-read-the-selection). An editor at The Forge copies a post's category to the posts selected beside it this way.

## The viewer's layout

Behind the Columns button above the table, the column manager lets each user arrange the list for their own work, with no code in the resource. It lists every column, and for each one:

- a checkbox shows or hides a `toggleable()` column, and is disabled for the other columns;
- a field sets the column's width in pixels, from 48 to 960, and clearing it lets the column fit its content again;
- Pin keeps the column at the start of the table, after the selection checkboxes, at the width it had when pinned, while the other columns scroll sideways beneath it;
- the arrows move the column up or down, within the pinned columns or within the rest.

Below the list, Compact and Comfortable choose how dense the rows are. Changes collect in a draft until Apply, so the table doesn't shift with every click, and "Reset layout" brings the draft back to the table as the resource declares it. Each control is a checkbox, a button or a number field, so the layout can be changed with a keyboard and a screen reader as well as with a pointer.

The Columns button appears once a column is `toggleable()`, so a table whose columns are always visible, such as The Forge's categories list, has none. The manager opens as a dropdown, or as a modal with `.column_manager_layout(ColumnManagerLayout::Modal)`, which suits a table with many columns, and `.column_manager_columns(2)` arranges its list in that many columns, from one to four. `.density(TableDensity::Comfortable)` gives the rows the room of the comfortable density until the user picks one, as the moderation queue does for the two lines of each comment and for tapping on a phone; otherwise rows start compact.

The browser keeps each user's layout for each panel and resource, so it survives reloads and later visits until the user logs out, and it never reaches the server. When a deploy removes or renames a column, that column drops out of the stored layout and the rest of the layout stays. A browser that keeps no storage, as some private windows don't, shows the declared layout on every visit.

On The Forge's posts list, an editor pins the title to keep it in sight while reading across the row, hides the slug and widens the stage, and every admin of the newsroom keeps the columns they read most at the start.
