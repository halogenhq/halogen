# Filters

- [Introduction](#introduction)
- [Available filters](#available-filters)
- [Ternary filters](#ternary-filters)
- [Select filters](#select-filters)
- [Date filters](#date-filters)
- [Query filters](#query-filters)
- [Layout](#layout)

## Introduction

A table's `.filters((..))` narrows its records. Each filter takes a typed column, a relation, or a query of the resource's own, and reads its state from the URL as `filter[name]`, so `/admin/posts?filter[published]=1&filter[stage][]=draft` is a list that can be bookmarked and shared. The list applies only the filters that the table declares, and ignores any other `filter[..]` and any value a filter doesn't offer. `filters` takes a tuple of up to 32 filters, or an array or `Vec` of one type; call it again to add more.

Every filter has a `name`, the key it reads, which defaults to its column's name, and a `label`, which defaults to that name in sentence case and takes words or a key of the application's [catalog](panel.md#languages). `tab` is the key of the list's [tabs](columns.md#tabs), so a filter of that name panics as the panel builds the table. A filter's `default` filters the list while the URL sets none of the table's filters, as when the list first opens. Each active filter shows a chip above the table that removes it, beside a Reset that removes them all. A filter on a column that the user may not see, through the column's `visible_when`, leaves the table with the column (see [Options of every column](columns.md#options-of-every-column)).

## Available filters

| Filter | Column types | Options of its own |
|---|---|---|
| `TernaryFilter` | `bool` or `Option<bool>` on its value; any other `Option` on whether it is set | `placeholder`, `true_label`, `false_label`, `default(true)` |
| `SelectFilter` | The columns a `Select` writes | `options`, `placeholder`, `multiple`, `searchable`, `has_empty_option`, `empty_option_label`, `default(value)` |
| `SelectFilter::relationship(Post::category, Category::name)` | A relation, and a text column of its related model | as `SelectFilter`, and `preload` |
| `DateFilter` | `Timestamp`, `civil::Date`, `civil::DateTime`, or an `Option` of one | None |
| `QueryFilter::new("upcoming")` | None: the resource's `#[filter("upcoming")]` method | `toggle`, `default()` |

## Ternary filters

A `TernaryFilter` offers yes, no and either. On a `bool` column it filters on the value; on any other nullable column, such as a post's cover, it filters on whether the column is set. `placeholder`, `true_label` and `false_label` name the three choices, which read "All", "Yes" and "No" without them:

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

A `SelectFilter` keeps the records whose column holds the chosen option, or with `multiple()`, one of the chosen options, as `filter[stage][]=draft&filter[stage][]=ready`. It reads the URL's value as the column's type, so `filter[views]=3` compares a number column with the number 3. Only the values of its `options` filter the list, and a filter reads at most 1,000 values. `searchable()` lets the user narrow the options by typing, and `has_empty_option()` adds a choice for the records without a value, which `empty_option_label` names; a filter can't be both `multiple` and have an empty option.

`SelectFilter::relationship(Post::category, Category::name)` filters through a relation, as `filter[category]=3`, and is named after it. It offers the related records, labelled by the title column, that the panel's resource of the related model lets the user see: those of that resource's `query` scope, and only to a user whom its `view_any` allows. The list page carries the first 50 by title. A filter with more related records searches them on the server as the user types, starting with those 50, as a `searchable()` filter does whatever their number; a `searchable()` filter loads none with the page unless `preload()` starts it with the first ones. The chip of an active filter shows the chosen records' titles, which one query reads however many are chosen. The Forge's posts list filters by stage, author and category:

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
                SelectFilter::relationship(Post::user, User::name).label("Author").searchable(),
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

A `DateFilter` keeps the records from one day, until another, or between both, inclusive, as `filter[created_at]=2026-01-01..2026-01-31` or `filter[created_at]=..2026-01-31`. The days of a timestamp column run from midnight to midnight in the [panel's time zone](panel.md#time-zones), so that a filter keeps the records that the list shows on those days, and the days of a `civil::DateTime` column are its own wall days. The Forge's support team filters subscribers by when they subscribed, and opens the list on the confirmed subscribers:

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

A `QueryFilter` applies a query of the resource's own, in a method marked `#[filter("name")]` that takes the list's query, the user and the filter's value. It shows as a checkbox, or with `toggle()` as a switch, and `default()` turns it on until the URL says otherwise. `#[halogen::resource]` checks that the two match: a `QueryFilter::new` with no method of its name fails to compile, and a method that no filter applies fails the boot. The Forge's organisers plan ahead, so the meetups list shows upcoming meetups unless asked otherwise:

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

    /// The "Upcoming" toggle, on by default.
    #[filter("upcoming")]
    fn upcoming(query: Builder<Meetup>, _user: &User, _value: &FilterValue) -> Builder<Meetup> {
        query.filter(Meetup::starts_at.ge(Timestamp::now()))
    }
}
# fn main() {}
```

## Layout

Up to three filters show above the table, and the rest in a popover behind a Filters button. `.filters_layout(FiltersLayout::AboveContent)` shows them all above the table, as The Forge's posts list does, and `FiltersLayout::Dropdown` puts them all in the popover, as its subscribers list does.
