# Filters

- [Introduction](#introduction)
- [Available filters](#available-filters)
- [Ternary filters](#ternary-filters)
- [Select filters](#select-filters)
- [Date filters](#date-filters)
- [Query filters](#query-filters)
- [Layout](#layout)

## Introduction

A table's `.filters((..))` narrows its records. Each filter takes a typed column, or a relation, and reads its state from the URL as `filter[name]`, so `/admin/posts?filter[published]=1&filter[stage][]=draft` is a list that can be bookmarked and shared. The list endpoint applies only the filters that the table declares, whatever else the URL holds.

Every filter has `name`, the key it reads, which defaults to its column's name, and `label`. A filter's `default` filters the list while its URL sets no filter, as when it first opens. Each active filter shows a chip above the table that removes it, beside a Reset.

## Available filters

| Filter | Column types | Options of its own |
|---|---|---|
| `TernaryFilter` | `bool` or `Option<bool>` on its value; any other `Option` on whether it is set | `placeholder`, `true_label`, `false_label`, `default(true)` |
| `SelectFilter` | The columns a `Select` writes | `options`, `placeholder`, `multiple`, `searchable`, `has_empty_option`, `empty_option_label`, `default(value)` |
| `SelectFilter::relationship(Post::category, Category::name)` | A `#[belongs_to]` relation, and a text column of its related model | as `SelectFilter`, and `preload` |
| `DateFilter` | `Timestamp`, `civil::Date`, or an `Option` of one | None: it keeps the records from one day, until another, or both |
| `QueryFilter::new("mine")` | None: the resource's `#[filter("mine")]` method | `toggle`, `default()` |

## Ternary filters

A `TernaryFilter` on a `bool` filters on its value: yes, no, or either. On any other nullable column, such as a post's cover or a subscriber's confirmation time, it filters on whether the column is set:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{SelectFilter, Table, TernaryFilter, TextColumn};
use halogen::HasOptions;

use crate::models::{Category, Post, PostPolicy, Stage, User};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = "title")]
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
                SelectFilter::new(Post::stage)
                    .options(Stage::options())
                    .multiple()
                    .placeholder("Any stage"),
                SelectFilter::relationship(Post::user, User::name).label("Author"),
                SelectFilter::relationship(Post::category, Category::name)
                    .label("Category")
                    .preload()
                    .has_empty_option()
                    .empty_option_label("Uncategorized"),
            ))
    }
}
# fn main() {}
```

## Select filters

A `SelectFilter` keeps the records whose column holds the chosen option, or with `multiple()` one of the chosen options, as `filter[stage][]=draft&filter[stage][]=ready`. A filter takes at most 1,000 values.

`SelectFilter::relationship(Post::category, Category::name)` filters through a `#[belongs_to]` relation, as `filter[category]=3`, and offers the related records that the panel's resource of the related model lets the viewer see, under its `query` scope and its `view_any`. It searches them on the server as the user types, or with `preload()` loads few with the page; the chip of an active filter shows the chosen records' labels. `has_empty_option()` adds an option for the records without a related record, which `empty_option_label` names.

## Date filters

A `DateFilter` keeps the records from one day, until another, or between both, as `filter[created_at]=2026-01-01..2026-01-31`. The moderation queue filters comments by when they arrived, and support filters subscribers by when they subscribed, confirmed ones first:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{DateFilter, FiltersLayout, SelectFilter, Table, TernaryFilter, TextColumn};
use halogen::HasOptions;

use crate::models::{Subscriber, SubscriberPolicy, SubscriberStatus};

#[halogen::resource(model = Subscriber, policy = SubscriberPolicy, record_title_attribute = "email")]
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

A `QueryFilter` runs a query of the resource's own, in a method marked `#[filter("name")]`, which takes the list's query, the user and the filter's value. `toggle()` makes it a switch, and `default()` turns it on until the URL says otherwise. A `QueryFilter::new` with a literal name and no such method is a compile error, and the panel fails to boot on any other mismatch. The Forge's organisers plan ahead, so the meetups list shows upcoming meetups unless asked otherwise:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{FilterValue, QueryFilter, SortDirection, Table, TextColumn};
use laravel::db::Builder;
use laravel::time::Timestamp;

use crate::models::{Meetup, MeetupPolicy, User};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = "title")]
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

Up to three filters show above the table, and more in a Filters popover, unless `.filters_layout(FiltersLayout::AboveContent)` shows them all above it, as The Forge's posts list does, or `FiltersLayout::Dropdown` puts them all in the popover, as its subscribers list does.
