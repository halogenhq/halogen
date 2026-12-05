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
- [The viewer's layout](#the-viewers-layout)

## Introduction

The list page of a resource is the table that its `table` method builds. A table holds columns, and around them the [filters](filters.md), the tabs, the search, the sort and the pagination. A column is bound to a typed model column, such as `Post::title`, and each formatting option exists only for the column types it suits: `date_time()` compiles on a timestamp or a date, `money("VND")` on a number and `IconColumn::boolean()` on a `bool`, and nowhere else.

Everything the user sets on a list is in its URL, such as `/admin/posts?search=rust&sort=-published_at&filter[stage][]=draft&page=2`, so a filtered list can be bookmarked or sent to a colleague. The browser keeps each user's last query of each list, and opening the list without one, from the sidebar or after a save, brings it back. The server reads from the URL only what the table declares, its searchable and sortable columns, its filters and its tabs, and ignores the rest.

What the browser keeps for a user, their lists' last queries, their tables' layouts and the records they opened last, is stored under their ID, so another user of the same browser never sees it, and logging out forgets all of it. `.without_query_persistence()` keeps no query at all for a list whose searches are themselves private, as The Forge's subscriber list, which staff search by readers' email addresses.

After a search, a filter, a tab, a sort or a page change, the table tells screen readers what it holds, in its pagination's summary, such as "Showing 1 to 10 of 12 results". The summary waits until the records have stopped changing for half a second, so a search typed letter by letter is read once.

## Available columns

| Column | Shows | Options of its own |
|---|---|---|
| `TextColumn` | A column of any type | `sortable`, `searchable` (on text), `without_search_folding`, `sort_collation`, `description`, `limit`, `wrap`, `line_clamp`, `copyable`, `badge`, `color`, `colors`, `labels`, `prefix`, `suffix`, `placeholder`, `default`, `icon`, `tooltip`; on a number, `numeric(0)` and `money("VND")`; on a `Timestamp`, `civil::Date` or `civil::DateTime`, `date`, `date_time`, `time` and `since`; on a list such as `Json<Vec<String>>`, `list` and `limit_list(2)` |
| `TextColumn::relationship(Post::user, User::name)` | A column of the related record | Those of `TextColumn`; `sortable` through a `#[belongs_to]` relation only |
| `TextColumn::count(Post::comments)` | The number of related records | Those of `TextColumn` |
| `TextColumn::exists`, `sum(User::posts, Post::fee)`, `avg` | Whether any record is related, or the sum or average of a column of the related records | Those of `TextColumn`, except `sortable` and `searchable` |
| `TextColumn::computed("name", \|subscriber: &Subscriber\| ..)` | What a closure computes from the record | Those of `TextColumn`, with `sortable_by([..])` in place of `sortable` and `searchable` |
| `IconColumn` | A column of any type, as icons | `sortable`, `icons`, `colors`; on a `bool`, `boolean`, `true_icon`, `false_icon`, `true_color`, `false_color` |
| `ImageColumn` | An image's URL or path, a list of them, or an `Option` of one | `alt` or `decorative`, one of which it requires; `sortable`, `circular`, `size`, `default_url`, `disk`, `visibility`; on a list, `stacked` and `limit` |

When none of these fits, a [custom column](plugins.md#custom-fields-columns-and-entries) renders its cells with your own React.

## Options of every column

These options apply to every kind of column:

- `label` replaces the header, which is the column's name in sentence case unless set. It takes words, or a key of the application's [catalog](panel.md#languages) for a header in the user's language. `header_tooltip` adds an explanation to the header.
- `toggleable()` lets users hide the column in the table's column manager, and `toggleable_hidden_by_default()` keeps it hidden until they show it (see [The viewer's layout](#the-viewers-layout)).
- `alignment(Alignment::Center)` aligns the cells, `width("8rem")` fixes the column's width, and `visible_from(Breakpoint::Md)` hides the column on screens narrower than the breakpoint.
- `sort_nulls(Nulls::First)` places the records without a value first when the list is sorted (see [Sorting](#sorting)).
- `visible_when(PostPolicy::view_fee)` shows the column only to the users whom a `#[policy]` method without a record allows, and `hidden()` shows it to no one.

A column that a user may not see is gone from their page entirely. Its values are taken out of the records before they are sent, and the list can't be searched, sorted or filtered by it. That is how The Forge keeps what the magazine pays its writers away from the writers.

## Text columns

`TextColumn` shows the value as text, and its options decide how.

Dates and numbers show as stored until an option formats them. `date_time`, `date`, `time` and `since` format a timestamp in the viewer's locale and the [panel's time zone](panel.md#time-zones), and `since` shows how long ago it was, as "3 days ago", with the full date on hover. A `civil::Date` or a `civil::DateTime` is a calendar date or a wall time with no zone, so it reads the same wherever the viewer is. `numeric(2)` shows a number with that many decimal places, in the viewer's locale, and `money("VND")` as an amount of an ISO 4217 currency; a currency that isn't three letters fails the boot. A formatted number aligns to the end of its cell.

`badge()` shows the value as a badge, gray until `color` or `colors` colors it, and `labels` shows a label in place of each value. `colors` and `labels`, like an `IconColumn`'s `icons` and `colors`, take pairs of a value of the column's own type and what it shows, such as `(true, Color::Success)` on a `bool` column; when two pairs name the same value, the later one wins. `halogen::Color` is `Primary`, `Gray`, `Success`, `Warning`, `Danger` or `Info`, each of which follows the panel's [brand colors](panel.md#branding-and-theme). An enum supplies all of them at once: `Stage::options()` gives the labels of an enum that implements `halogen::HasOptions`, and `Stage::colors()` and `Stage::icons()` the colors and icons of one that derives `halogen::HasColor` or `HasIcon` (see [Choices](fields.md#choices)), so a stage looks the same in the form, the list and the View page.

The other options shape the cell:

- `description(Post::excerpt)` shows another column of the record beneath the value.
- `limit(60)` cuts a long text after that many characters and shows the whole on hover. `wrap()` lets the text run onto more lines, and `line_clamp(2)` wraps it and stops after that many lines.
- `prefix` and `suffix` frame the value, `icon` puts an icon before it, and `tooltip` explains each cell on hover or focus.
- `copyable()` adds a button that copies the value, which The Forge's editors use to paste a tag's hashtag into a social post.
- `placeholder("Uncategorized")` shows muted text for an empty value, while `default(0)` stands in for it with a value of the column's type, formatted like any other.
- A list shows its items separated by commas, or one per line with `list()`, and `limit_list(2)` shows the first items and how many more there are.

The Forge's posts list colors each post's stage, names its author and category, and shows its fee to the admins alone. Its many columns lay out in a modal of two columns in the column manager (see [The viewer's layout](#the-viewers-layout)), and its rows can be selected for "Copy category to selected" (see [Rows and selection](#rows-and-selection)):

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
                TextColumn::new(Post::stage)
                    .badge()
                    .labels(Stage::options())
                    .colors(Stage::colors()),
                TextColumn::relationship(Post::user, User::name).label("Author").sortable().searchable(),
                TextColumn::relationship(Post::category, Category::name)
                    .label("Category")
                    .placeholder("Uncategorized"),
                IconColumn::new(Post::published).boolean().alignment(Alignment::Center),
                TextColumn::new(Post::published_at).date_time().sortable(),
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

`TextColumn::relationship(Post::user, User::name)` reaches through a relation and shows a column of the related record, or nothing when the record has none. Such a column is searchable through any relation. It is sortable only through a `#[belongs_to]` relation, where the foreign key sits on the record itself, and the panel refuses to boot when another relation is made sortable.

Four constructors summarize the records of a relation that relates many:

- `count(Post::comments)` shows how many there are, and is sortable.
- `exists` shows whether there are any.
- `sum` adds up a column of theirs, and shows 0 when there are none.
- `avg` averages a column of theirs, and shows nothing when none has a value.

`exists`, `sum` and `avg` can't be sorted or searched. The list loads a page's related records, or their aggregate, with one more query for all of the page's rows, never a query per row. The Forge's staff list sums up each writer's work:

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

`IconColumn` draws an icon for each value: `icons` picks the icon of each value and `colors` its color. An icon is one of lucide's, such as `Icon::MapPin`, or one that the application's asset module draws, named as `Icon::custom("forge-anvil")` (see [Icons](panel.md#icons)). A value without an icon shows nothing. On a `bool` column, `boolean()` draws `true` as a check in the success color and `false` as a cross in the danger color; `true_icon`, `false_icon`, `true_color` and `false_color` change either side, and each of them makes the column boolean.

`ImageColumn` shows an image from the URL that the column holds or, with `disk`, from a path on that disk, such as the path that a `FileUpload` stores. Files of the disk named `public` show by their public URLs. Files of any other disk show by signed URLs that last 30 minutes, issued only for the records the user may view; `visibility` chooses one or the other explicitly. An image column doesn't compile until it says what its images are for: `alt` gives the text that screen readers read in their place, and `decorative()` marks them as adding nothing that the row doesn't already say. `circular()` crops the images to circles, `size` sets their height in pixels, 40 by default, and `default_url` shows an image for a record without one. A list of images shows them side by side, `stacked()` overlaps them, and `limit(3)` shows the first ones and how many more there are.

A meetup's row shows whether it happens online or at a venue, and a venue's row shows its photos:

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

The list shows a search box as soon as one column is searchable, and none otherwise. A column becomes searchable with its own `searchable()`, which only text columns have. To search columns of other types, or columns that the table doesn't show, list them on the table: `.searchable((Post::id, Post::slug))` searches a text column for the words it contains, and any other column for a word that parses as the column's type and equals its value, so `42` finds the post whose ID is 42.

The search breaks the user's text into words, and a record matches when every word, or every `"quoted phrase"`, appears in one of the searchable columns: "rust release" finds "Release notes for Rust". `.split_search_terms(false)` looks for the whole text instead, which suits The Forge's moderators, who paste in an exact spam phrase. The server keeps the first 1,000 characters of a search, and searches for a text of more than 50 words as a whole.

A search ignores case and accents: "pho" and "PHỞ" both find "Phở", and "huong" finds the posts of Trần Thị Hương through the author column. How the database does this depends on its engine:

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

- **MySQL and MariaDB** compare with an accent- and case-insensitive collation, `utf8mb4_0900_ai_ci` on MySQL and `utf8mb4_uca1400_ai_ci` on MariaDB.
- **SQLite** ignores the case of ASCII letters only, as its `LIKE` does: "pho" finds "Pho" but neither "Phở" nor "PHỞ", because laravel-rust offers no way to fold Unicode text on SQLite's connections.

`without_search_folding()` makes a text column match the exact text, case and accents included. The Forge searches its old links this way, since they are paths:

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

A column with `sortable()` sorts the list when the user clicks its header. The URL spells the sort as `sort=title`, or `sort=-title` for descending order. `.default_sort(Comment::created_at, SortDirection::Desc)` sorts a list whose URL names no sort, and shows the arrow in that column's header; the list may be sorted by that column whether or not the column is `sortable()`. A computed column has no database column of its own, so `sortable_by([Subscriber::first_name, Subscriber::email])` names the model columns it sorts by, one after the other, and a second call adds tie-breakers of another type.

Every sort follows two rules on every database, for each column it orders by, including the columns of `sortable_by` and `default_sort`:

- Records without a value come last, in either direction. The Forge's drafts have no publication date, so they follow the published posts however the list is sorted by Published at. `sort_nulls(Nulls::First)` brings them to the top instead, as the newsletter puts its unscheduled issues before the scheduled ones.
- Text sorts alphabetically, with upper and lower case together. PostgreSQL, MySQL and MariaDB use the database's collation, which orders a UTF-8 database by language, and SQLite uses `NOCASE`, which folds ASCII letters only. `sort_collation(Collation::Binary)` sorts a text column by code point instead, upper case first, as paths and codes need.

A cursor-paginated table compares its sorted columns as they are stored, and so keeps the database's own order of text.

## Pagination

A table pages by number and shows the total. Users choose 10, 25, 50 or 100 rows a page. `.paginated([25, 50, 100])` sets the sizes on offer, and a request for any other size gets the default; `.default_pagination_page_option(50)` sets that default, which is the first size on offer unless set. No page holds more than 100 rows.

Counting the records of a large table is slow, so two modes skip the count:

- `.simple_paginate()` offers previous and next only, and tells whether a next page exists by fetching one record more than it shows.
- `.cursor_paginate()` also offers previous and next only, and pages after a cursor rather than an offset, so deep pages stay fast. A cursor holds the values of the sorted columns, which can't be `NULL`: a cursor-paginated table may sort only by columns that never hold `NULL`, including those of `sortable_by` and `default_sort`, and never by a `count`. The panel refuses to boot otherwise, and names the sort and the column.

The Forge's subscriber list is long. Not every reader gives a last name, so the name column sorts by first name, then by email address, which every reader has. Staff search it by readers' addresses, which the browser doesn't keep once they leave the list:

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

`.tabs([..])` adds tabs above the list. The URL names the open tab, as `?tab=pending`, and the first tab is open when it names none. `Tab::new("pending")` is labelled "Pending" from its name, unless `label` gives other words or a catalog key, and `icon` puts an icon before the label. `filter(Comment::status, CommentStatus::Pending)` keeps the records whose column equals the value, or is `NULL` when the value is `None`; further `filter` calls narrow the tab, so a record must match them all. `badge_count()` shows how many records the tab holds, which only a table that pages by number counts.

The Forge's moderation queue has a tab for each status of a comment and shows the newest comments first. The same table also sets the empty state, the polling, the selection, the rows and their density that the next sections describe:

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

A list with no records at all shows an empty state headed by the resource's plural label, as "No comments", with a button to create the first record for a user who may. `.empty_state_heading(..)`, `.empty_state_description(..)` and `.empty_state_icon(..)` replace its heading, add a line beneath it and set its icon, as the moderation queue does. When a search or a filter is what empties the list, it says that no records match, as "No comments match", and offers a Reset button instead.

`.poll(Duration::from_secs(30))` reloads the list's records at that interval while the page is open, so incoming comments reach the moderators as they work. A reload keeps the query and the selection, and polling pauses while a save is on its way.

## Rows and selection

A row links to its record's edit page, or to its View page for a user who may only view the record. The page behind the link is prefetched when the mouse button goes down on the row, so it is often on its way before the click completes, and a pointer that sweeps across the rows fetches nothing. The row the user chose is marked at once while its page loads. `.record_url(|post: &Post| ..)` links each row to a URL of your own, which may be relative or use `http`, `https`, `mailto` or `tel`; a row whose URL is `None`, or has another scheme, isn't a link. `.without_record_url()` leaves every row unlinked, as in the moderation queue, which works through its row actions. The list's New button paints the create page's empty form at once, from the schema the list already holds, and the server's answer fills in the rest without disturbing what the user has typed. The create page offers "Create & create another", which saves and opens a blank form, unless the table sets `.without_create_another()`.

The rows take one stop in the page's tab order, on the row that last had the focus, and the keyboard works along them: ↑ and ↓ move to the previous and next row, Home and End to the first and last, Enter opens the row's record, and Space or `x` selects the row. The keys work only while a row has the focus, and leave a field in the row alone, so they stay on when the user turns single-key shortcuts off. The shortcut sheet that `?` opens lists them under "Rows of the table", with the row actions' own [shortcuts](actions.md#triggers), which run on the focused row. A moderator works through the queue this way, approving the focused comment with `A`.

Each row shows its [actions](actions.md#record-actions) in the same two places: at most one action inline, and the others in a menu at the row's end, so the lists of a panel look alike and the actions line up down the table.

The checkboxes of the rows select records for the [bulk actions](actions.md#bulk-actions), on the current page or across every record the list matches. Once a row is selected, the selection bar floats over the table, without moving its rows: it stays in view at the top of the table as the page scrolls, and sits at the bottom of the screen on a phone or a touch screen. It counts the selection, offers to select every record the list matches, and shows two or three bulk actions as buttons, with the rest in a "More actions" menu. A bulk action runs on at most 1,000 records, or the number that `.max_selectable_records(500)` sets, and on none when the selection holds more; the bar offers every matching record only when they fit that limit. `.select_current_page_only()` removes that offer, so a selection holds only rows that the user ticked page by page, which suits a cursor-paginated table, since it has no total to select.

`.selectable()` shows the checkboxes for a table whose records no bulk action needs, for the record actions that read the selection with [`access_selected_records`](actions.md#actions-that-read-the-selection), as an editor copies a post's category to the posts they selected.

## The viewer's layout

The table's column manager lets each user arrange the list for their own work, with no code in the resource:

- show or hide each `toggleable()` column;
- pin columns to the start of the table, where they stay in view as the rest scroll sideways, with the selection checkboxes before them;
- move a column up or down, among the pinned columns or among the others;
- give a column a width in pixels, from 48 to 960, or clear the width to let the column fit its content; a pinned column keeps the width it had when it was pinned;
- choose compact or comfortable rows.

The manager's Columns button shows once a column is `toggleable()`; a table whose columns can't be hidden, as The Forge's categories, shows none. The changes wait until Apply, so the table doesn't shift at each click, and Reset returns the draft to the columns as the resource declares them. The manager opens as a dropdown, or with `.column_manager_layout(ColumnManagerLayout::Modal)` as a modal, which suits a table with many columns, and `.column_manager_columns(2)` lists the columns in two columns, up to four. `.density(TableDensity::Comfortable)` gives the rows the room of the comfortable density until the user chooses, as the moderation queue does for the two lines of each comment and a tap on a phone; the rows are compact otherwise.

The browser keeps each user's layout per panel and resource, so it survives a reload and every later visit, and logging out forgets it. The layout belongs to the browser and never reaches the server. A column that the resource no longer has, after a deploy that removes or renames it, drops out of the stored layout while the rest of it stays; a browser that keeps no storage, as in some private windows, shows the declared layout each time. Every control in the manager is a checkbox, a button or a number field, so the layout can be changed with a keyboard or a screen reader as well as a pointer.

On The Forge's posts list, an editor pins the title, hides the slug and widens the stage, and the newsroom's admins each keep the columns they read most first.
