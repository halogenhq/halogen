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

## Introduction

A resource's `table` builds its list page: the columns, the [filters](filters.md), the tabs, the search, the sorting and the pagination. Every column takes a typed column, such as `Post::title`, and the options that format a value compile only for the column types they fit: `date_time()` on a timestamp or a date, `money("VND")` on a number, `IconColumn::boolean()` on a `bool`.

The list's state lives in the URL, as `/admin/posts?search=rust&sort=-published_at&filter[stage][]=draft&page=2`, so that a filtered list can be bookmarked and shared. The browser remembers each list's last query, and a visit to the list without one, such as from the sidebar or after a save, returns to it. The server reads only what the table declares, its searchable and sortable columns, its filters and its tabs, whatever else the URL says. When a search, a filter, a tab, a sort or another page brings its records, the table tells screen readers what it shows, in the words of its pagination, such as "Showing 1 to 10 of 12 results"; a typed search is announced once the typing pauses.

## Available columns

| Column | Column types | Options of its own |
|---|---|---|
| `TextColumn` | Any | `sortable`, `searchable` (text only), `without_search_folding`, `sort_collation`, `description`, `limit`, `wrap`, `line_clamp`, `copyable`, `badge`, `color`, `colors`, `labels`, `prefix`, `suffix`, `placeholder`, `default`, `icon`, `tooltip`; on a number, `numeric(0)`, `money("VND")`; on a `Timestamp`, `civil::Date` or `civil::DateTime`, `date`, `date_time`, `time`, `since`; on a list such as `Json<Vec<String>>`, `list`, `limit_list(2)` |
| `TextColumn::relationship(Post::user, User::name)` | A column of a related record | As `TextColumn`; `sortable` through a `#[belongs_to]` relation |
| `TextColumn::count(Post::comments)` | How many records a relation relates | As `TextColumn` |
| `TextColumn::exists`, `sum(User::posts, Post::fee)`, `avg` | Whether a relation relates any record, or the sum or average of their column | As `TextColumn`, without `sortable` and `searchable` |
| `TextColumn::computed("name", \|subscriber: &Subscriber\| ..)` | What the closure computes from the record | As `TextColumn`, with `sortable_by([..])` in place of `sortable` and `searchable` |
| `IconColumn` | Any | `sortable`, `icons`, `colors`; on a `bool`, `boolean`, `true_icon`, `false_icon`, `true_color`, `false_color` |
| `ImageColumn` | An image's URL or path, a list of them, or an `Option` of one | `alt` or `decorative`, one of which it needs; `sortable`, `circular`, `size`, `default_url`, `disk`, `visibility`; on a list, `stacked`, `limit` |

A column of your own, whose cell is your React, is a [custom column](plugins.md#custom-fields-columns-and-entries).

## Options of every column

Every column has these options:

- `label`, which defaults to the column's name in sentence case and takes words or a key of the application's [catalog](panel.md#languages), and `header_tooltip`, which explains the column in its header.
- `toggleable()`, which lets users hide the column, and `toggleable_hidden_by_default()`, which hides it until they show it. The browser remembers which columns each user hid, per panel and resource.
- `alignment(Alignment::Center)`, `width("8rem")` and `visible_from(Breakpoint::Md)`, which shows the column only on screens at least that wide.
- `sort_nulls(Nulls::First)`, which orders the records without a value (see [Sorting](#sorting)).
- `visible_when(PostPolicy::view_fee)`, which shows the column only to the users whom a `#[policy]` method without a record allows, and `hidden()`, which shows it to nobody.

A column that the user may not see leaves the page whole: its values leave the records, and the table can't be searched, sorted or filtered by it, so that The Forge's writers never receive what the magazine pays them.

## Text columns

`TextColumn` shows a value as text. A timestamp shows as stored until `date_time`, `date`, `time` or `since` formats it in the viewer's locale and the [panel's time zone](panel.md#time-zones), while a `civil::Date` or a `civil::DateTime` has no zone and reads the same everywhere. A number shows as stored until `numeric(2)` formats it with that many decimal places, or `money("VND")` as an amount of an ISO 4217 currency; a formatted number aligns at the end.

`badge()` shows the value as a badge, gray unless `color` or `colors` colors it, and `labels` shows a label for each value. `colors` and `labels`, as `IconColumn`'s `icons` and `colors`, take pairs of a value of the column's own type and what it shows, such as `(true, Color::Success)` on a `bool` column, and a later pair for the same value wins. An enum gives them all at once: one that implements `halogen::HasOptions` gives its labels as `Stage::options()`, and one that derives `halogen::HasColor` or `HasIcon` gives its colors as `Stage::colors()` and its icons as `Stage::icons()` (see [Choices](fields.md#choices)). `halogen::Color` is one of `Primary`, `Gray`, `Success`, `Warning`, `Danger` and `Info`.

`description(Post::excerpt)` shows another column of the record under the value. `limit(60)` cuts a long text, which shows whole on hover, `wrap()` wraps it, and `line_clamp(2)` wraps it and keeps its first lines. `prefix` and `suffix` frame the value, `icon` shows an icon before it, `tooltip` explains each cell, and `copyable()` copies the value with a click, as The Forge's editors paste a tag's hashtag into a social post. `placeholder` shows for an empty value, and `default(0)` stands in for one, formatted as any other value. A list shows its items separated by commas, or one per line with `list()`, and `limit_list(2)` shows its first items and how many more there are.

The Forge's posts list shows each post's stage in its color, its author and category, and its fee to the admins alone:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Alignment, Breakpoint, IconColumn, Table, TextColumn};
use halogen::{HasColor, HasOptions};

use crate::models::{Category, Post, PostPolicy, Stage, User};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((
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
    }
}
# fn main() {}
```

## Relationship columns

`TextColumn::relationship(Post::user, User::name)` shows a column of the record that a relation relates, or nothing when there is none. On a text column, it searches through any relation, and it sorts only through a `#[belongs_to]` relation, whose foreign key the record holds, which the panel checks when it boots. `count` shows how many records a relation relates, and sorts by it when `sortable()`. `exists` shows whether there are any, `sum` the sum of their column, 0 when there are none, and `avg` its average, or nothing when none has a value; these three neither sort nor search. The list loads each page's related records, or their aggregate, with one more query. The Forge's staff list sums up each writer's work:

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

`IconColumn` shows an icon for each value, which `icons` and `colors` choose: one of lucide's, such as `Icon::MapPin`, or one that the application's asset module draws, as `Icon::custom("forge-anvil")` (see [Icons](panel.md#icons)). On a `bool` column, `boolean()` shows a check or a cross, which `true_icon`, `false_icon`, `true_color` and `false_color` change.

`ImageColumn` shows an image from its URL, or with `disk`, from a path on that disk, such as a `FileUpload`'s. The disk named `public` serves public URLs, and any other disk signed URLs that last 30 minutes, unless `visibility` says otherwise. An image column compiles only once `alt` describes its images, or `decorative()` says that they add nothing the row doesn't say, so that every image has a text alternative. `circular()` crops the images round, `size` sets their height in pixels, 40 unless set, and `default_url` shows an image for a record without one; on a list of images, `stacked()` overlaps them, and `limit(3)` shows the first ones and how many more there are.

A meetup's row shows where it happens and whether its agenda is set, and a venue's row its photos:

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

A list with searchable columns has a search box, and a list without any has none. Only text columns are searchable through a column's own `searchable()`. The search splits into words, and a record matches when each word, or each `"quoted phrase"`, is in one of the searchable columns, so that "rust release" finds "Release notes for Rust". `.split_search_terms(false)` searches for the whole text instead, as The Forge's moderators paste an exact spam phrase. `.searchable((Post::id, Post::slug))` on the table searches more columns, shown or not: a text column for the words it contains, and any other column for a word that decodes as its type and equals its value, such as a post's ID. The search is cut to 1,000 characters, and a search of more than 50 words is searched for as a whole.

The search ignores case and accents, so that "pho" and "PHỞ" both find "Phở", and "huong" finds the posts of Trần Thị Hương through the author column. Postgres does it with the `unaccent` extension, which a migration creates:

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

MySQL and MariaDB compare with an accent- and case-insensitive collation, `utf8mb4_0900_ai_ci` and `utf8mb4_uca1400_ai_ci`. SQLite's `LIKE` ignores the case of ASCII letters only, so that on SQLite "pho" finds "Pho" but neither "Phở" nor "PHỞ": laravel-rust offers no way to fold Unicode text on SQLite's connections. `without_search_folding()` searches a text column for the exact text, telling case and accents apart, as The Forge's old links are paths:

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

`sortable()` lets users sort by a column, which the URL spells `sort=title`, or `sort=-title` for descending. `.default_sort(Comment::created_at, SortDirection::Desc)` sorts a list whose URL asks for no sort, with the header showing its arrow, and lets the list be sorted by that column whether or not it is `sortable()`. A computed column sorts by the model columns that `sortable_by([Subscriber::first_name, Subscriber::email])` names, in turn; calling it again adds a tie-breaker of another type.

A sort orders the same way on every database, by two rules that apply to every column it orders by, those that only `sortable_by` and `default_sort` name included:

- The records without a value come last in both directions, so that The Forge's drafts, which have no publication date, follow the published posts whichever way Published at sorts. `sort_nulls(Nulls::First)` puts them first, as the newsletter's unscheduled issues come before the scheduled ones.
- Text sorts alphabetically, upper and lower case together: in the database's collation on Postgres, MySQL and MariaDB, which a UTF-8 database orders by language, and with `NOCASE` on SQLite, which folds ASCII letters only. `sort_collation(Collation::Binary)` sorts a text column by code point, upper case first, as for paths and codes.

A cursor-paginated table compares its sort's columns as they are, so that it keeps the database's own order of text.

## Pagination

A table pages by number, with a total, and offers 10, 25, 50 or 100 rows a page. `.paginated([25, 50, 100])` sets the sizes it offers, which are the only ones a request may ask for, and `.default_pagination_page_option(50)` the size it starts with, which is otherwise the first it offers; no page holds more than 100 rows. Two modes skip the count, which a large table needs:

- `.simple_paginate()` offers previous and next only.
- `.cursor_paginate()` pages after a cursor rather than an offset, which keeps deep pages fast. A cursor holds the sorted columns' values, which can't be `NULL`, so a cursor-paginated table sorts only by columns that never hold `NULL`, those of `sortable_by` and `default_sort` included, and never by a `count`. The panel fails to boot otherwise, naming the sort and the column.

The Forge's subscribers are a long list. Some readers give no last name, so the name sorts by the first name and then the address, which every reader has:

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
    }
}
# fn main() {}
```

## Tabs

`.tabs([..])` puts tabs above the list, which the URL names as `?tab=pending`; the first is open without one. `Tab::new("pending")` is labelled "Pending" unless `label` gives other words or a catalog key, and `icon` adds an icon. `filter(Comment::status, CommentStatus::Pending)` keeps the records whose column holds the value, or is `NULL` for `None`, and each further `filter` narrows them again. `badge_count()` shows how many records the tab holds, in a table that pages by number.

The Forge's moderation queue has a tab per status, newest comments first. The same table sets the empty state, the polling, the selection and the rows that the next sections describe:

```rust
# use app::*;
use std::time::Duration;

use halogen::form::{Form, TextInput};
use halogen::table::{SortDirection, Tab, Table, TextColumn};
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
    }
}
# fn main() {}
```

## Empty states and polling

A list without any record says so: "No comments" for the comments resource, unless `.empty_state_heading(..)`, `.empty_state_description(..)` and `.empty_state_icon(..)` say otherwise, as the moderation queue does. A search or a filter that matches nothing offers a Reset instead. `.poll(Duration::from_secs(30))` reloads the records while the list is open, keeping the selection, so that incoming comments reach the moderators as they work.

## Rows and selection

Each row links to the record's edit page, or to its View page for a user who may only view it, and prefetches that page as the pointer passes over it, or on a page of more than 50 rows, as the button goes down. `.record_url(|post: &Post| ..)` links the rows elsewhere, to a relative URL or an `http`, `https`, `mailto` or `tel` one; a record without such a URL isn't a link. `.without_record_url()` links the rows nowhere, as the moderation queue works from its row actions. The create page offers "Create & create another", which saves and returns to a blank form, unless the table says `.without_create_another()`.

A user selects rows for the [bulk actions](actions.md#bulk-actions), on the page or across every record that the list matches. A bulk action runs on at most 1,000 records, or as many as `.max_selectable_records(500)` says, and on none when more are selected; the list offers to select every matching record only when they are no more. `.select_current_page_only()` leaves that offer out, so that a selection holds the rows of the pages the user selected, as a cursor-paginated table has no total to select across.
