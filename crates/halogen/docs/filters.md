# Filters

- [Introduction](#introduction)
- [Available filters](#available-filters)
- [Ternary filters](#ternary-filters)
- [Select filters](#select-filters)
- [Date filters](#date-filters)
- [Query filters](#query-filters)
- [Layout](#layout)
- [The applied query](#the-applied-query)

## Introduction

Filters narrow the records of a resource's list. A table declares them with `.filters((..))`, which takes a tuple of up to 32 filters, or an array or `Vec` of one type, and adds them after those it has, so a long table can call it more than once. Each filter is bound to a typed column of the table's model, to one of its relations, or to a query method of the resource, so a filter on another model's column doesn't compile.

A filter keeps its state in the URL, under `filter[name]`: `/admin/posts?filter[published]=1&filter[stage][]=draft` is a filtered list that a user can bookmark or send to a colleague. The server reads only the filters that the table declares, and only the values that a filter offers; it ignores any other `filter[..]` key and value, and the list's controls show what it applied (see [The applied query](#the-applied-query)).

`name` sets the key that a filter reads. It defaults to the column's name, and `tab` is the key of the list's [tabs](columns.md#tabs), so a filter named `tab` panics as the panel builds the table. `label` defaults to the name in sentence case, as "Email verified at", and takes words or a key of the application's [catalog](panel.md#languages). The label shows above the filter's control and names it for screen readers. `default` filters the list whenever the URL sets none of the table's filters, as when the list first opens.

Each active filter shows a chip above the table, such as "Stage: Draft, Ready" or "Subscribed from 2026-01-01", that removes it. Reset, beside the chips, clears the search and returns every filter to its default, while a user who removes every chip sees the whole list, unfiltered even by the defaults. Each change visits the list, and once the records arrive the table tells screen readers what it shows. A filter on a column that the user may not see leaves the table with the column (see [Options of every column](columns.md#options-of-every-column)). A test sets a list's filters by typed column, as `filter(Post::published, true)` (see [Visiting pages](testing.md#visiting-pages)).

## Available filters

| Filter | Column types | Options of its own |
|---|---|---|
| `TernaryFilter` | `bool` or `Option<bool>` on its value; any other `Option` on whether it is set | `placeholder`, `true_label`, `false_label`, `default(true)` |
| `SelectFilter` | The columns a `Select` writes | `options`, `placeholder`, `multiple`, `searchable`, `has_empty_option`, `empty_option_label`, `default(value)` |
| `SelectFilter::relationship(Post::category, Category::name)` | A relation, and a text column of its related model | as `SelectFilter`, and `preload` |
| `DateFilter` | `Timestamp`, `civil::Date`, `civil::DateTime`, or an `Option` of one | `time`, on a column with a time |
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

A `SelectFilter` keeps the records whose column holds the chosen option. It takes the columns that a form's `Select` writes, and reads the URL's value as the column's type, so `filter[views]=3` compares a number column with the number 3. `options` lists the choices as `(value, label)` pairs, such as an enum's `Stage::options()`, and only those values filter the list. `placeholder` words the choice that filters nothing, "All" by default.

`multiple()` lets the user choose several options, sent as `filter[stage][]=draft&filter[stage][]=ready`, and keeps the records that hold any of them; a filter reads at most 1,000 values from the URL. Each option of a multiple filter carries a checkbox, and its trigger shows the one chosen option's label, or how many are chosen, as "2 selected". `has_empty_option()` adds a choice for the records without a value, labelled "None" unless `empty_option_label` says otherwise. A list query can't keep the records equal to some values and those without one, so a filter that is both `multiple` and `has_empty_option` panics as the panel builds the table.

A filter of more than seven choices opens with a search field above them, which narrows them as the user types, and `searchable()` adds the field to a shorter one. A list of more than a hundred choices renders only the rows in view as the user scrolls or moves through it by keyboard. On a phone, a searchable filter opens in a full-height sheet, so that its choices stay above the keyboard.

`SelectFilter::relationship(Post::category, Category::name)` filters through a relation, as `filter[category]=3`, and is named after it. Its choices are the related records, labelled by the title column, that the panel's resource of the related model lets the user see: those in that resource's `query` scope, offered only to a user whom its `view_any` allows. The list page carries the first 50 by title. Past 50, the filter searches the related records on the server as the user types, starting from those first 50. A `searchable()` filter always searches on the server, and loads no records with the page unless `preload()` starts it with the first ones, as The Forge's comments queue searches the magazine's posts without reading any as the queue opens. The chip of an active relationship filter shows the chosen records' titles, which one query reads however many are chosen.

The Forge's posts list filters by stage, author and category, and lists the posts that no section holds as "Uncategorized". Its seven sections and "Uncategorized" open under a search field:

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

A `DateFilter` keeps the records of a range of days, inclusive: from one day, until another, or between both. The user picks the range on one calendar, with a From and an Until field above it that also take typed dates, or with a preset: today, yesterday, the last 7 or 30 days, this month, last month or this year, counted in the panel's time zone. The fields sit side by side, and on a phone one above the other. The URL holds the range as `from..until`, either of which may be left out, as `filter[created_at]=2026-01-01..2026-01-31` or `filter[created_at]=..2026-01-31`. A range with a day that isn't a date, or with no day at all, filters nothing.

The days of a `Timestamp` column run from midnight to midnight in the [panel's time zone](panel.md#time-zones), so a filter keeps exactly the records that the list shows on those days, wherever the user's browser is. A `civil::Date` column's days are its dates, and a `civil::DateTime` column's are its own wall days, which no zone shifts.

`time()` adds a time of day, to the minute, beside each end on a column with a time, which the URL holds after the day, as `filter[created_at]=2026-01-01T09:00..2026-01-01T17:30`. The range then runs from the start of its first minute to the end of its last, and an end without a time still covers its whole day. A `Timestamp` column reads the times in the panel's time zone, and a `civil::DateTime` column as its own wall times. A column of dates holds no time, so `time()` on one panics as the panel builds the table, and a filter without `time()` ignores a range whose ends carry a time.

The Forge's support team works with confirmed, subscribed readers, so its subscribers list opens on them, and filters the readers by the days they subscribed:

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

Its moderators narrow a burst of spam to the minutes it arrived in, in their own time zone:

```rust
# use app::*;
use halogen::form::{Form, Textarea};
use halogen::table::{DateFilter, Table, TextColumn};

use crate::models::{Comment, CommentPolicy};

#[halogen::resource(model = Comment, policy = CommentPolicy, record_title_attribute = Comment::author_name)]
impl CommentResource {
    fn form(form: Form<Comment>) -> Form<Comment> {
        form.components((Textarea::new(Comment::body).required(),))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table
            .columns((TextColumn::new(Comment::created_at).date_time().sortable(),))
            .filters((DateFilter::new(Comment::created_at).label("Received").time(),))
    }
}
# fn main() {}
```

## Query filters

A `QueryFilter` narrows the list with a query of the resource's own, for a question that no column answers alone, such as "my posts" or "upcoming meetups". `QueryFilter::new("upcoming")` reads `filter[upcoming]`, and while its value is `1` or `true`, the resource's method marked `#[filter("upcoming")]` runs with the list's query, the user and the filter's value, and returns the narrowed query. The filter shows as a checkbox, or with `toggle()` as a switch, with its label beside it, and `default()` turns it on until the URL says otherwise.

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

The table's toolbar keeps its search, the Filters button when it has one, and Columns on its first row, so the row stays in place however many filters are set.

A table of up to three filters shows them above the records, in a group named "Filters". A table of four or more puts them all in a dropdown behind the Filters button, whose badge counts the active ones. The dropdown is headed "Filters", with a Reset beside the heading while a filter is active. `.filters_layout(FiltersLayout::AboveContent)` keeps every filter above the table however many there are, and `FiltersLayout::Dropdown` puts even a few in the dropdown, as The Forge's subscribers list does with its three, which leaves the readers' rows the page's width.

Either way, the filters sit in a grid of equal columns, each with its label above its control. Above the table, they take two columns from `sm` up and four from `lg` up; in the dropdown, one, as wide as the widest filter needs. `.filters_form_columns(..)` sets the columns from each breakpoint up, and a dropdown widens to hold them side by side. The Forge's posts list keeps its six filters above the table, in two rows of three on a desk's screen:

```rust
# use app::*;
use halogen::form::{Breakpoints, Form, TextInput};
use halogen::table::{FiltersLayout, Table, TernaryFilter, TextColumn};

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
                TernaryFilter::new(Post::cover).label("Cover"),
            ))
            .filters_layout(FiltersLayout::AboveContent)
            .filters_form_columns(Breakpoints {
                sm: Some(2),
                lg: Some(3),
                ..Breakpoints::default()
            })
    }
}
# fn main() {}
```

## The applied query

The list page's `query` prop says what the list applied of the URL, and the search field, the sort, the page size, the page and the filters show it:

- a sort by a column that the table sorts by, or by its default sort; any other sort is dropped, and the records keep the table's order;
- a page size that the table offers in `paginated(..)`, or else its default page size;
- the search of a table that searches;
- the filters that the table declares, a select filter with only the options it offers, and the list's tab;
- the page that the records show, which is the last one for a page past it.

So `/admin/posts?sort=-password&per_page=100000` lists the posts in the table's order, ten to a page, and its controls say so, rather than showing a sort and a page size that the list never applied.

The pagination below the table shows nothing under an empty first page. A page turned through it brings the table's top into view, and moves the focus to the table, once the page's records arrive.
