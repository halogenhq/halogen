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

A filter narrows the records that a resource's list shows. The table declares its filters with `.filters((..))`, which takes a tuple of up to 32 filters of any kinds, or an array or `Vec` of filters of one kind. Each call adds its filters after those the table already has, so a table with many of them can make several calls. Every filter is bound to something typed: a column of the table's model, one of the model's relations, or a query method of the resource. A filter over another model's column therefore doesn't compile.

The URL holds the filters' state, under `filter[name]`. `/admin/posts?filter[published]=1&filter[stage][]=draft` is a filtered list that a user can bookmark or send to a colleague. The server reads a `filter[..]` key only when the table declares that filter, and a value only when the filter offers it; it ignores every other key and value, and the list's controls show what it applied (see [The applied query](#the-applied-query)).

Every filter takes these options:

- `name` sets the key that the filter reads from the URL, which is the column's name unless set. `tab` is the key of the list's [tabs](columns.md#tabs), so a filter named `tab` panics as the panel builds the table.
- `label` takes words or a key of the application's [catalog](panel.md#languages), and is the name in sentence case unless set, as "Email verified at". It shows above the filter's control and names the control for screen readers.
- `default` applies the filter whenever the URL sets none of the table's filters, as it does when the list first opens.

Each change of a filter visits the list, and once the records arrive, the table tells screen readers what it shows. A filter over a column that the user may not see is dropped from the table along with that column (see [Options of every column](columns.md#options-of-every-column)). A test sets a list's filters by typed column, as `filter(Post::published, true)` (see [Visiting pages](testing.md#visiting-pages)).

## Available filters

| Filter | Column types | Options of its own |
|---|---|---|
| `TernaryFilter` | `bool` or `Option<bool>` on its value; any other `Option` on whether it is set | `placeholder`, `true_label`, `false_label`, `default(true)` |
| `SelectFilter` | The columns a `Select` writes | `options`, `placeholder`, `multiple`, `searchable`, `has_empty_option`, `empty_option_label`, `default(value)` |
| `SelectFilter::relationship(Post::category, Category::name)` | A relation, and a text column of its related model | as `SelectFilter`, and `preload` |
| `DateFilter` | `Timestamp`, `civil::Date`, `civil::DateTime`, or an `Option` of one | `time`, on a column with a time |
| `QueryFilter::new("upcoming")` | None: the resource's `#[filter("upcoming")]` method | `toggle`, `default()` |

## Ternary filters

A `TernaryFilter` asks a question that the answer yes or no settles, and lets the user leave it unasked. Over a `bool` or `Option<bool>` column, it keeps the records that hold the chosen value. Over any other nullable column, such as a post's cover, the question is whether the column holds a value at all. The three choices read "All", "Yes" and "No"; `placeholder`, `true_label` and `false_label` reword them to fit the question. The list opens on the yes records with `default(true)`, and on the no records with `default(false)`.

The posts list of The Forge asks whether a post is published, and whether it has a cover:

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

A `SelectFilter` keeps the records whose column holds the option that the user chooses. It works on the columns that a form's `Select` writes, and reads the URL's value as the column's type, so `filter[views]=3` compares a number column with the number 3. `options` gives the choices as `(value, label)` pairs, such as an enum's `Stage::options()`, and no other value filters the list. `placeholder` words the choice that filters nothing, which reads "All" unless set.

**Several choices.** With `multiple()`, the user may choose several options, which the URL sends as `filter[stage][]=draft&filter[stage][]=ready`, and the list keeps the records that hold any of them. A filter reads at most 1,000 values from the URL. Each option carries a checkbox, and the filter's trigger shows the label of the one option chosen, or the number chosen, as "2 selected".

**No value.** `has_empty_option()` adds a choice that keeps the records without a value, labelled "None" unless `empty_option_label` gives another label. A list query can't keep both the records that equal some values and those that hold none, so a filter that is `multiple` and `has_empty_option` at once panics as the panel builds the table.

**Long lists of choices.** A filter of more than seven choices opens with a search field above them, which narrows them as the user types, and `searchable()` gives a shorter list the same field. Past a hundred choices, the list renders only the rows in view while the user scrolls or moves through it by keyboard. On a phone, a filter that searches opens in a sheet as tall as the screen, so that its choices stay above the keyboard.

**Relationships.** `SelectFilter::relationship(Post::category, Category::name)` filters through a relation, as `filter[category]=3`, and takes the relation's name. Its choices are the related records, labelled by the title column, that the panel's resource of the related model lets the user see: those within that resource's `query` scope, and only for a user whom its `view_any` allows. The list page carries the first 50 by title, and past 50, the filter searches the related records on the server as the user types, starting from those first 50. A `searchable()` relationship filter always searches on the server, and the page carries none of its records unless `preload()` starts it with the first ones. The Forge's comments queue searches the magazine's posts this way, without reading any of them as the queue opens. The chip of an active relationship filter shows the chosen records' titles, which one query reads however many records are chosen.

The posts list of The Forge filters by stage, author and category, and lists the posts that no section holds as "Uncategorized". With seven sections and "Uncategorized", the category filter opens under a search field:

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

A `DateFilter` keeps the records of a range of days, both ends included: from one day on, up to another, or between the two. The user picks the range on a single calendar, or types the days into its From and Until fields, or chooses a preset: today, yesterday, the last 7 days, the last 30 days, this month, last month or this year, each counted in the panel's time zone. The two fields stand side by side where the filter has the room, and one above the other where it hasn't, as on a phone.

The URL holds the range as `from..until`, and either end may be left out: `filter[created_at]=2026-01-01..2026-01-31` and `filter[created_at]=..2026-01-31` are both ranges. A range with an end that isn't a date, or with no end at all, filters nothing.

What a day spans depends on the column:

- a `Timestamp` column's days run from midnight to midnight in the [panel's time zone](panel.md#time-zones), so the filter keeps exactly the records that the list shows on those days, wherever the user's browser is;
- a `civil::Date` column's days are its dates;
- a `civil::DateTime` column's days are its own wall days, which no zone shifts.

**Times.** On a column with a time, `time()` adds a time of day, to the minute, beside each end. The URL writes it after the day, as `filter[created_at]=2026-01-01T09:00..2026-01-01T17:30`, and the range then runs from the start of its first minute to the end of its last. An end without a time still covers its whole day. A `Timestamp` column reads the times in the panel's time zone, and a `civil::DateTime` column as its own wall times. A column of dates has no time to compare, so `time()` on one panics as the panel builds the table, and a filter without `time()` ignores a range whose ends carry a time.

The support team of The Forge works with confirmed, subscribed readers, so its subscribers list opens on them, and filters the readers by the days they subscribed:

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

When spam arrives in a burst, the moderators narrow the comments to the minutes it came in, read in their own time zone:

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

A `QueryFilter` narrows the list with a query that the resource writes itself, for a question that no single column answers, such as "my posts" or "upcoming meetups". `QueryFilter::new("upcoming")` reads `filter[upcoming]`. While that value is `1` or `true`, the list's query goes through the resource's method marked `#[filter("upcoming")]`, together with the user and the filter's value, and the method returns the narrowed query. The filter shows as a checkbox with its label beside it, or as a switch with `toggle()`, and `default()` turns it on until the URL says otherwise.

`#[halogen::resource]` matches each filter with its method: a `QueryFilter::new` whose name no method carries doesn't compile, and a method that no filter applies fails the boot. The organisers of The Forge plan ahead, so the meetups list shows only the upcoming meetups until they turn the switch off:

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

The first row of the table's toolbar holds the search, the Filters button when the table has one, and Columns. The filters never share that row, so it stays where it is however many of them are set.

**Where the filters show.** With up to three filters, a table shows them above its records, in a group named "Filters". With four or more, it puts them all in a dropdown behind the Filters button, whose badge counts the filters that are active. The dropdown's heading reads "Filters", and while any filter is active, a Reset sits beside it. `.filters_layout(FiltersLayout::AboveContent)` keeps every filter above the table however many there are. `FiltersLayout::Dropdown` puts even a few in the dropdown, as The Forge's subscribers list does with its three, which leaves the readers' rows the full width of the page.

**The grid.** Wherever they show, the filters sit in a grid of equal columns, each filter with its label above its control. Above the table, the grid has two columns from the `sm` breakpoint up, and four from `lg` up. In the dropdown, it has a single column, as wide as the widest filter needs. `.filters_form_columns(..)` sets the number of columns from each breakpoint up, and the dropdown widens to hold them side by side. The posts list of The Forge keeps its six filters above the table, in two rows of three on a desk's screen:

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

**Active filters.** Above the table, each active filter shows as a chip that removes it, such as "Stage: Draft, Ready" or "Subscribed from 2026-01-01". The Reset beside the chips clears the search and returns every filter to its default. Removing every chip one by one is different: it leaves the whole list, which then ignores even the defaults.

## The applied query

The list page's `query` prop reports what the list applied of the URL, and the search field, the sort, the page size, the page and the filters show that, rather than what the URL asked for:

- the sort, when it is by a column that the table sorts by, or by its default sort; any other sort is dropped, and the records keep the table's order;
- the page size, when the table offers it in `paginated(..)`, or else the table's default page size;
- the search, when the table searches;
- the filters that the table declares, a select filter with only the options that it offers, and the list's tab;
- the page that the records show, which for a page past the last one is the last.

So `/admin/posts?sort=-password&per_page=100000` lists the posts in the table's order, ten to a page, and the list's controls say exactly that, instead of showing a sort and a page size that it never applied.

Under an empty first page, the pagination below the table shows nothing. When the user turns a page through it, the table's top comes into view, and the focus moves to the table, once the page's records arrive.
