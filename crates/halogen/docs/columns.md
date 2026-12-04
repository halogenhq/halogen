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
- [Rows and selection](#rows-and-selection)

## Introduction

A resource's `table` builds its list: the columns, the [filters](filters.md), the tabs, the search, the sorting and the pagination. Every column takes a typed column, such as `Post::title`, and the options that format a value compile only for the column types they fit: `date_time()` on a timestamp or a date, `money("VND")` on a number, `IconColumn::boolean()` on a `bool`.

The list's state lives in the URL, as `/admin/posts?search=rust&sort=-published_at&filter[stage][]=draft&page=2`, so a filtered list can be bookmarked and shared, and the browser remembers each list's last search, filters, tab and page, which a visit back to the list without them, such as from the sidebar or after a save, returns to. The list endpoint takes only the searchable and sortable columns that the table declares, whatever the URL says.

## Available columns

| Column | Column types | Options of its own |
|---|---|---|
| `TextColumn` | Any | `searchable` (text only), `limit`, `wrap`, `line_clamp`, `copyable`, `badge`, `color`, `colors`, `labels`, `prefix`, `suffix`, `placeholder`, `default`, `icon`, `tooltip` |
| `TextColumn` | A number, or an `Option` of one | also `numeric(0)`, `money("VND")` |
| `TextColumn` | `Timestamp`, `civil::Date`, or an `Option` of one | also `date`, `date_time`, `time`, `since` |
| `TextColumn` | A list such as `Json<Vec<String>>` | also `list`, `limit_list(2)` |
| `TextColumn::relationship(Post::user, User::name)` | A related record's column, through a relation | as `TextColumn`, `sortable` and `searchable` through the relation |
| `TextColumn::count(Post::comments)`, `exists`, `sum(User::posts, Post::fee)`, `avg` | An aggregate of a relation's records | as `TextColumn`, and `sortable` |
| `TextColumn::computed("name", \|subscriber: &Subscriber\| ..)` | What the closure returns | as `TextColumn`, and `sortable_by([..])` rather than `sortable` and `searchable` |
| `IconColumn` | Any | `icons`, `colors`; on a `bool`, `boolean`, `true_icon`, `false_icon`, `true_color`, `false_color` |
| `ImageColumn` | An image's URL or path, a `String`, or a list of them, or an `Option` of one | `alt` or `decorative`, which it needs; `circular`, `size`, `default_url`, `disk`, `visibility`; on a list, `stacked`, `limit` |

A column of your own, whose cell is your React, is a [custom column](plugins.md#custom-fields-columns-and-entries).

## Options of every column

Every column has `label`, `sortable`, `toggleable`, which lets users hide it, `toggleable_hidden_by_default`, `alignment(Alignment::Center)`, `width("8rem")`, `visible_from(Breakpoint::Md)`, `header_tooltip`, `description(Post::excerpt)`, which shows another column under the value, `hidden()` and `visible_when(PostPolicy::view_fee)`. The browser remembers which columns each user hid, per panel and resource.

`visible_when` shows a column only to the users whom a policy method allows, and `hidden()` to nobody. A column that the user may not see leaves the page: the schema, the records, and the table's search, sorts and filters on its column, so The Forge's writers never receive what the magazine pays them.

## Text columns

`TextColumn` shows a value as text. A timestamp shows as it is stored until `date_time`, `date`, `time` or `since` formats it in the viewer's locale and time zone, and a number until `numeric` or `money` does, aligned at the end. `badge()` shows it as a badge, colored by its value with `colors`, and `labels` shows a label for each value. `colors`, `icons` and `labels` take values of the column's own type, such as `(true, Color::Success)` on a `bool` column, and a later pair for the same value wins; an enum that implements `halogen::HasOptions` gives its labels with `Stage::options()`. `halogen::Color` is one of `Primary`, `Gray`, `Success`, `Warning`, `Danger` and `Info`.

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Alignment, Breakpoint, IconColumn, Table, TextColumn};
use halogen::{Color, HasOptions};

use crate::models::{Category, Post, PostPolicy, Stage, User};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = "title")]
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
                .colors([(Stage::Pitch, Color::Gray), (Stage::InReview, Color::Warning), (Stage::Ready, Color::Success)]),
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

`limit(60)` cuts a long text, `line_clamp(2)` shows its first lines, and `tooltip` explains the cell. `copyable()` copies the value with a click, as The Forge's editors paste a tag's hashtag into a social post. `placeholder` shows for an empty value, and `default(0)` stands in for one.

## Relationship columns

`TextColumn::relationship(Post::user, User::name)` shows a column of a `#[belongs_to]` relation's record, and sorts and searches through the relation. `count`, `exists`, `sum` and `avg` show an aggregate of a relation's records, computed in the list's query, and sort by it:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Post, PostPolicy, User, UserPolicy};

#[halogen::resource(model = User, policy = UserPolicy, slug = "staff", record_title_attribute = "name")]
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

`TextColumn::exists(Meetup::agenda_items)` shows whether a meetup has a programme yet.

## Icon and image columns

`IconColumn` shows an icon for each value, and `boolean()` a check or a cross on a `bool` column, whose icons and colors `true_icon`, `false_icon`, `true_color` and `false_color` change. `ImageColumn` shows an image from its URL, or from a path on a disk, such as a `FileUpload`'s, which a private disk serves through signed URLs. It compiles only once `alt` describes its images, or `decorative()` says that they add nothing the row doesn't say, so every image has a text alternative.

```rust
# use app::*;
use halogen::form::{FileVisibility, Form, TextInput};
use halogen::table::{IconColumn, ImageColumn, Table, TextColumn};
use halogen::{Color, Icon};

use crate::models::{Meetup, MeetupPolicy, Venue, VenuePolicy};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = "title")]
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

#[halogen::resource(model = Venue, policy = VenuePolicy, record_title_attribute = "name")]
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

A list with searchable columns has a search box over them, and a list without any has none. The search splits into words, and a record matches when each word, or each `"quoted phrase"`, is in one of those columns, so "rust release" finds "Release notes for Rust"; `.split_search_terms(false)` searches for the whole text instead, as The Forge's moderators paste an exact spam phrase. `.searchable((Post::id, Post::slug))` on the table searches more columns, shown or not: a text column for the words it contains, and any other column for a word that decodes as its type and equals its value, such as a post's ID. A search holds at most 1,000 characters and 50 words.

The search ignores case and accents on every database, so "pho" and "PHỞ" both find "Phở", and "huong" finds the posts of Trần Thị Hương through the author column. Postgres does it with the `unaccent` extension, which a migration creates:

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

MySQL and MariaDB compare with an accent- and case-insensitive collation, `utf8mb4_0900_ai_ci` and `utf8mb4_uca1400_ai_ci`. SQLite's `LIKE` ignores the case of ASCII letters only, so on SQLite "pho" finds "Pho" but neither "Phở" nor "PHỞ", until laravel-rust folds Unicode text on SQLite. `without_search_folding()` searches a text column for the exact text, telling case and accents apart, as The Forge's old links are paths:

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

`sortable()` lets users sort by a column, and `.default_sort(Comment::created_at, SortDirection::Desc)` sorts a list whose URL asks for no sort, with the header showing its arrow. A computed column sorts by the columns that `sortable_by([Subscriber::last_name])` names; calling it again adds a tie-breaker. The URL spells a sort as `sort=title`, or `sort=-title` for descending.

A sort orders the same way on every database. The records without a value come last in both directions, so The Forge's drafts, which have no publication date, follow the published posts whichever way Published at sorts; `sort_nulls(Nulls::First)` puts them first, as the newsletter's unscheduled issues come before the scheduled ones. Text sorts alphabetically, upper and lower case together: in the database's collation on Postgres, MySQL and MariaDB, which a UTF-8 database orders by language, and with `NOCASE` on SQLite, which folds ASCII letters only. `sort_collation(Collation::Binary)` sorts a text column by code point, upper case first, as for paths and codes. A cursor-paginated table compares its sort's columns as they are, so it keeps the database's own order of text there.

## Pagination

Tables page by number, with a total, and offer 10, 25, 50 or 100 rows a page; `.paginated([25, 50, 100])` and `.default_pagination_page_option(50)` change them, and a page holds at most 100 rows. `.simple_paginate()` pages with previous and next only, without counting, and `.cursor_paginate()` pages after a cursor, which keeps deep pages fast on a large table and never counts it. A cursor can't point past a `NULL`, so in a cursor-paginated table make only columns that never hold `NULL` sortable; the boot check fails otherwise. The Forge's subscribers are a long list:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Subscriber, SubscriberPolicy};

#[halogen::resource(model = Subscriber, policy = SubscriberPolicy, record_title_attribute = "email")]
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
                .sortable_by([Subscriber::last_name])
                .sortable_by([Subscriber::first_name]),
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

`.tabs([..])` puts tabs above the list, read from `?tab=`; the first is open without one. `Tab::new("pending").filter(Comment::status, CommentStatus::Pending)` narrows its records by a column's value, `icon` adds an icon, and `badge_count()` counts its records in a table that pages by number. `.empty_state_heading(..)`, `.empty_state_description(..)` and `.empty_state_icon(..)` set what a list without records says, and a search or filter that matches nothing offers a Reset instead. `.poll(Duration::from_secs(30))` reloads the records while the list is open, keeping the selection. The Forge's moderation queue has them all:

```rust
# use app::*;
use std::time::Duration;

use halogen::form::{Form, TextInput};
use halogen::table::{SortDirection, Tab, Table, TextColumn};
use halogen::Icon;

use crate::models::{Comment, CommentPolicy, CommentStatus};

#[halogen::resource(model = Comment, policy = CommentPolicy, record_title_attribute = "author_name")]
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

## Rows and selection

Each row links to the record's edit page, or to its View page for a user who may only view it, and prefetches that page as the pointer passes over it. `.record_url(|post: &Post| ..)` links rows elsewhere, only to a relative URL or an `http`, `https`, `mailto` or `tel` one, and `.without_record_url()` links them nowhere, as the moderation queue works from its row actions. The create page offers "Create & create another", which saves and returns to a blank form, unless the table says `.without_create_another()`.

A user selects rows for the [bulk actions](actions.md#bulk-actions), on the page or across every record that the list matches. `.max_selectable_records(500)` caps a selection, 1,000 by default, and a larger one runs on none; `.select_current_page_only()` keeps selection to the page, as a cursor-paginated table has no total to select across.
