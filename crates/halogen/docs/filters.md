# Filters

- [Introduction](#introduction)
- [Available filters](#available-filters)
- [Ternary filters](#ternary-filters)
- [Select filters](#select-filters)
- [Date filters](#date-filters)
- [Query filters](#query-filters)
- [Layout](#layout)

## Introduction

Filters narrow the records of a resource's list. A table declares them with `.filters((..))`, which takes a tuple of up to 32 filters, or an array or `Vec` of one type, and adds them after those it has, so a long table can call it more than once. Each filter is bound to a typed column of the table's model, to one of its relations, or to a query method of the resource, so a filter on another model's column doesn't compile.

A filter keeps its state in the URL, under `filter[name]`: `/admin/posts?filter[published]=1&filter[stage][]=draft` is a filtered list that a user can bookmark or send to a colleague. The server reads only the filters that the table declares, and only the values that a filter offers; it ignores any other `filter[..]` key and value.

`name` sets the key that a filter reads. It defaults to the column's name, and `tab` is the key of the list's [tabs](columns.md#tabs), so a filter named `tab` panics as the panel builds the table. `label` defaults to the name in sentence case, as "Email verified at", and takes words or a key of the application's [catalog](panel.md#languages). `default` filters the list whenever the URL sets none of the table's filters, as when the list first opens.

Each active filter shows a chip above the table, such as "Stage: Draft, Ready" or "Subscribed from 2026-01-01", that removes it. Reset, beside the chips, clears the search and returns every filter to its default, while a user who removes every chip sees the whole list, unfiltered even by the defaults. Each change visits the list, and once the records arrive the table tells screen readers what it shows. A filter on a column that the user may not see leaves the table with the column (see [Options of every column](columns.md#options-of-every-column)). A test sets a list's filters by typed column, as `filter(Post::published, true)` (see [Visiting pages](testing.md#visiting-pages)).

## Available filters

| Filter | Column types | Options of its own |
|---|---|---|
| `TernaryFilter` | `bool` or `Option<bool>` on its value; any other `Option` on whether it is set | `placeholder`, `true_label`, `false_label`, `default(true)` |
| `SelectFilter` | The columns a `Select` writes | `options`, `placeholder`, `multiple`, `searchable`, `has_empty_option`, `empty_option_label`, `default(value)` |
| `SelectFilter::relationship(Post::category, Category::name)` | A relation, and a text column of its related model | as `SelectFilter`, and `preload` |
| `DateFilter` | `Timestamp`, `civil::Date`, `civil::DateTime`, or an `Option` of one | None |
| `QueryFilter::new("upcoming")` | None: the resource's `#[filter("upcoming")]` method | `toggle`, `default()` |

## Ternary filters

A `TernaryFilter` asks a yes-or-no question and lets the user leave it unasked. On a `bool` or `Option<bool>` column it keeps the records of that value; on any other nullable column, such as a post's cover, it asks whether the column is set. Its three choices read "All", "Yes" and "No" unless `placeholder`, `true_label` and `false_label` word them for the question. `default(true)` opens the list on the yes records, and `default(false)` on the no records.

The Forge's posts list asks whether a post is published and whether it has a cover:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TernaryFilter, TextColumn};

use crate::models::{Post, PostPolicy};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((TextColumn::new(Post::title).sortable().searchable(),))
            .filters((
                TernaryFilter::new(Post::published),
                TernaryFilter::new(Post::cover)
                    .label("Cover")
                    .placeholder("With or without a cover")
                    .true_label("With a cover")
                    .false_label("Without a cover"),
            ))
    }
}
# fn main() {}
```

## Select filters

A `SelectFilter` keeps the records whose column holds the chosen option. It takes the columns that a form's `Select` writes, and reads the URL's value as the column's type, so `filter[views]=3` compares a number column with the number 3. `options` lists the choices as `(value, label)` pairs, such as an enum's `Stage::options()`, and only those values filter the list. `placeholder` words the choice that filters nothing, "All" by default, and `searchable()` lets the user narrow a long list of choices by typing.

`multiple()` lets the user choose several options, sent as `filter[stage][]=draft&filter[stage][]=ready`, and keeps the records that hold any of them; a filter reads at most 1,000 values from the URL. `has_empty_option()` adds a choice for the records without a value, labelled "None" unless `empty_option_label` says otherwise. A list query can't keep the records equal to some values and those without one, so a filter that is both `multiple` and `has_empty_option` panics as the panel builds the table.

`SelectFilter::relationship(Post::category, Category::name)` filters through a relation, as `filter[category]=3`, and is named after it. Its choices are the related records, labelled by the title column, that the panel's resource of the related model lets the user see: those in that resource's `query` scope, offered only to a user whom its `view_any` allows. The list page carries the first 50 by title. Past 50, the filter searches the related records on the server as the user types, starting from those first 50. A `searchable()` filter always searches on the server, and loads no records with the page unless `preload()` starts it with the first ones, as The Forge's comments queue searches the magazine's posts without reading any as the queue opens. The chip of an active relationship filter shows the chosen records' titles, which one query reads however many are chosen.

The Forge's posts list filters by stage, author and category, and lists the posts that no section holds as "Uncategorized":

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{FiltersLayout, SelectFilter, Table, TextColumn};
use halogen::HasOptions;

use crate::models::{Category, Post, PostPolicy, Stage, User};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((TextColumn::new(Post::title).sortable().searchable(),))
            .filters((
                SelectFilter::new(Post::stage)
                    .options(Stage::options())
                    .multiple()
                    .placeholder("Any stage"),
                // Past 50 staff, the filter searches the masthead on the server.
                SelectFilter::relationship(Post::user, User::name).label("Author"),
                SelectFilter::relationship(Post::category, Category::name)
                    .label("Category")
                    .has_empty_option()
                    .empty_option_label("Uncategorized"),
            ))
            .filters_layout(FiltersLayout::AboveContent)
    }
}
# fn main() {}
```

## Date filters

A `DateFilter` keeps the records of a range of days, inclusive: from one day, until another, or between both. The user picks the days in two date inputs, and the URL holds them as `from..until`, either of which may be left out, as `filter[created_at]=2026-01-01..2026-01-31` or `filter[created_at]=..2026-01-31`. A range with a day that isn't a date, or with no day at all, filters nothing.

The days of a `Timestamp` column run from midnight to midnight in the [panel's time zone](panel.md#time-zones), so a filter keeps exactly the records that the list shows on those days, wherever the user's browser is. A `civil::Date` column's days are its dates, and a `civil::DateTime` column's are its own wall days, which no zone shifts.

The Forge's support team works with confirmed, subscribed readers, so its subscribers list opens on them, and filters the readers by when they subscribed:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{DateFilter, FiltersLayout, SelectFilter, Table, TernaryFilter, TextColumn};
use halogen::HasOptions;

use crate::models::{Subscriber, SubscriberPolicy, SubscriberStatus};

#[halogen::resource(model = Subscriber, policy = SubscriberPolicy, record_title_attribute = Subscriber::email)]
impl SubscriberResource {
    fn form(form: Form<Subscriber>) -> Form<Subscriber> {
        form.components((TextInput::new(Subscriber::email).email().required().unique(),))
    }

    fn table(table: Table<Subscriber>) -> Table<Subscriber> {
        table
            .columns((TextColumn::new(Subscriber::email).sortable().searchable(),))
            .filters((
                SelectFilter::new(Subscriber::status)
                    .options(SubscriberStatus::options())
                    .default(SubscriberStatus::Subscribed),
                TernaryFilter::new(Subscriber::confirmed_at)
                    .label("Confirmed")
                    .default(true),
                DateFilter::new(Subscriber::created_at).label("Subscribed"),
            ))
            .filters_layout(FiltersLayout::Dropdown)
    }
}
# fn main() {}
```

## Query filters

A `QueryFilter` narrows the list with a query of the resource's own, for a question that no column answers alone, such as "my posts" or "upcoming meetups". `QueryFilter::new("upcoming")` reads `filter[upcoming]`, and while its value is `1` or `true`, the resource's method marked `#[filter("upcoming")]` runs with the list's query, the user and the filter's value, and returns the narrowed query. The filter shows as a checkbox, or with `toggle()` as a switch, and `default()` turns it on until the URL says otherwise.

`#[halogen::resource]` pairs the filters with their methods: a `QueryFilter::new` whose name no method carries doesn't compile, and a method that no filter applies fails the boot. The Forge's organisers plan ahead, so the meetups list shows the upcoming meetups unless they turn the switch off:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{FilterValue, QueryFilter, SortDirection, Table, TextColumn};
use laravel::db::Builder;
use laravel::time::Timestamp;

use crate::models::{Meetup, MeetupPolicy, User};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = Meetup::title)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table
            .columns((TextColumn::new(Meetup::starts_at).date_time().sortable(),))
            .filters([QueryFilter::new("upcoming").label("Upcoming").toggle().default()])
            .default_sort(Meetup::starts_at, SortDirection::Asc)
    }

    /// The "Upcoming" switch, on by default.
    #[filter("upcoming")]
    fn upcoming(query: Builder<Meetup>, _user: &User, _value: &FilterValue) -> Builder<Meetup> {
        query.filter(Meetup::starts_at.ge(Timestamp::now()))
    }
}
# fn main() {}
```

## Layout

A table of up to three filters shows them side by side above the records. A table of four or more puts them all in a popover behind a Filters button, whose badge counts the active ones. `.filters_layout(FiltersLayout::AboveContent)` keeps every filter above the table however many there are, as The Forge's posts list does with its six, and `FiltersLayout::Dropdown` puts even a few in the popover, as its subscribers list does with its three.
