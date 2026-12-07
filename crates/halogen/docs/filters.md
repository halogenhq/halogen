# Filters

- [Introduction](#introduction)
- [Available filters](#available-filters)
- [Ternary filters](#ternary-filters)
- [Select filters](#select-filters)
- [Date filters](#date-filters)
- [Query filters](#query-filters)
- [Custom filters](#custom-filters)
- [The query builder](#the-query-builder)
- [Layout](#layout)
- [The filters form](#the-filters-form)
- [Deferred filters](#deferred-filters)
- [Active filters](#active-filters)
- [The applied query](#the-applied-query)

## Introduction

A filter narrows the records that a resource's list shows. The table declares its filters with `.filters((..))`, which takes a tuple of up to 32 filters of any kinds, or an array or `Vec` of filters of one kind. Each call adds its filters after those the table already has, so a table with many of them can make several calls. Every filter is bound to something typed: a column of the table's model, one of the model's relations, a query method of the resource, or, for the query builder, constraints on the model's columns. A filter over another model's column therefore doesn't compile.

The URL holds the filters' state, under `filter[name]`. `/admin/posts?filter[published]=1&filter[stage][]=draft` is a filtered list that a user can bookmark or send to a colleague. A filter whose value has parts of its own, such as a custom filter's form or the query builder's rules, nests them under its key, as `filter[reading_time][min]=5`. The server reads a `filter[..]` key only when the table declares that filter, and a value only when the filter accepts it; it ignores every other key and value, and the list's controls show what it applied (see [The applied query](#the-applied-query)).

Every filter takes these options:

- `name` sets the key that the filter reads from the URL, which is the column's name unless set. `tab` is the key of the list's [tabs](columns.md#tabs), so a filter named `tab` panics as the panel builds the table.
- `label` takes words or a key of the application's [catalog](panel.md#languages), and is the name in sentence case unless set, as "Email verified at". It shows above the filter's control and names the control for screen readers.
- `default` applies the filter whenever the URL sets none of the table's filters, as it does when the list first opens.
- `always_on` shows the filter whatever the user chooses. Once one of a table's filters is always on, each of the others shows only while it filters the list, or once the user adds it from the "Add filter" menu below the filters.

A filter over a column that the user may not see is dropped from the table along with that column (see [Options of every column](columns.md#options-of-every-column)), and the query builder drops its constraints on such a column. A test sets a list's filters by typed column, as `filter(Post::published, true)`, or by name with a JSON value, as `filter_named("reading_time", json!({ "min": 5 }))` (see [Visiting pages](testing.md#visiting-pages)).

## Available filters

| Filter | Column types | Options of its own |
|---|---|---|
| `TernaryFilter` | `bool` or `Option<bool>` on its value; any other `Option` on whether it is set | `placeholder`, `true_label`, `false_label`, `default(true)` |
| `SelectFilter` | The columns a `Select` writes | `options`, `placeholder`, `multiple`, `searchable`, `has_empty_option`, `empty_option_label`, `default(value)` |
| `SelectFilter::relationship(Post::category, Category::name)` | A relation, and a text column of its related model | as `SelectFilter`, and `preload` |
| `DateFilter` | `Timestamp`, `civil::Date`, `civil::DateTime`, or an `Option` of one | `time`, on a column with a time |
| `QueryFilter::new("upcoming")` | None: the resource's `#[filter("upcoming")]` method | `toggle`, `default()` |
| `QueryFilter::new("reading_time").schema(..)` | None: the resource's `#[filter("reading_time")]` method, which receives the form's input | `indicators` |
| `QueryBuilder::new()` | The columns of its constraints: `TextConstraint`, `NumberConstraint`, `DateConstraint`, `BooleanConstraint` and `SelectConstraint`, and the relations of `RelationshipConstraint` | `constraints`, `max_rules`, `max_depth` |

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

**Several choices.** With `multiple()`, the user may choose several options, which the URL sends as `filter[stage][]=draft&filter[stage][]=ready`, or as `filter[stage][0]=draft&filter[stage][1]=ready`, and the list keeps the records that hold any of them. A filter reads at most 1,000 values from the URL. Each option carries a checkbox, and the filter's trigger shows the label of the one option chosen, or the number chosen, as "2 selected".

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

When spam arrives in a burst, the moderators of The Forge narrow the comments to the minutes it came in, read in their own time zone:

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

## Custom filters

A query filter whose question takes more than yes or no collects its answer with a form of its own. `.schema(|form: Form<I>| ..)` builds that form over an input type that derives `halogen::Input`, as an action's modal does, from the same fields, with the same rules. The form's fields travel in the URL under the filter's key, as `filter[reading_time][min]=5&filter[reading_time][max]=10`. The server validates them by the fields' rules before the resource's `#[filter]` method runs, and that method receives the input itself, typed, rather than a `FilterValue`. A value that the rules refuse filters nothing: the list ignores the filter, as it ignores any key it can't read. A filter with a form is neither a toggle nor on by default, and either combination panics as the panel builds the table.

The filter's chip says its label unless `.indicators(|input: &I| ..)` says more. The closure turns the validated input into the chips that the list shows, each an `Indicator`:

- `Indicator::new(label)` is a chip that the user can't remove on its own, which leaves the filter to Reset or to its form;
- `.removable()` lets the user remove it, which clears the whole filter;
- `.removing(I::field)` lets the user remove it, which clears that field of the form and keeps the others.

While the user types into a custom filter's fields in a list that applies filters as they change, the list waits until the typing stops (see [Deferred filters](#deferred-filters)).

The editors of The Forge fill a newsletter's slots with a quick read or a weekend long read, so the posts list asks for the reading time's bounds, in minutes:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Indicator, QueryFilter, Table, TextColumn};
use halogen::Input;
use laravel::db::Builder;
use serde::{Deserialize, Serialize};

use crate::models::{Post, PostPolicy, User};

/// The shortest and the longest read, in minutes.
#[derive(Input, Serialize, Deserialize)]
pub struct ReadingTime {
    pub min: Option<i32>,
    pub max: Option<i32>,
}

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((TextColumn::new(Post::title).sortable().searchable(),))
            .filters((QueryFilter::new("reading_time")
                .label("Reading time")
                .schema(|form: Form<ReadingTime>| {
                    form.columns(2).components((
                        TextInput::new(ReadingTime::min).label("From").integer().min_value(1).suffix("min"),
                        TextInput::new(ReadingTime::max).label("To").integer().min_value(1).suffix("min"),
                    ))
                })
                .indicators(|input: &ReadingTime| {
                    let mut chips = Vec::new();
                    if let Some(min) = input.min {
                        chips.push(Indicator::new(format!("Reads in {min} min or more")).removing(ReadingTime::min));
                    }
                    if let Some(max) = input.max {
                        chips.push(Indicator::new(format!("Reads in {max} min or less")).removing(ReadingTime::max));
                    }
                    chips
                }),))
    }

    /// The posts that read in at least `min` and at most `max` minutes.
    #[filter("reading_time")]
    fn reading_time(query: Builder<Post>, _user: &User, input: &ReadingTime) -> Builder<Post> {
        let query = match input.min {
            Some(min) => query.filter(Post::reading_time.ge(min)),
            None => query,
        };
        match input.max {
            Some(max) => query.filter(Post::reading_time.le(max)),
            None => query,
        }
    }
}
# fn main() {}
```

## The query builder

A `QueryBuilder` lets the user write the filter: a list of rules, all of which a record must match, and "or" blocks, each holding groups of rules of which any one group must match. A rule picks a constraint, an operator and the value the operator reads. `.constraints((..))` gives the constraints, a tuple of up to 16 of any types, or an array or `Vec` of one type, and each takes a column of the table's model whose type its operators compare:

| Constraint | Columns | Operators |
|---|---|---|
| `TextConstraint` | `String` or `Option<String>` | contains, starts with, ends with and equals, ignoring case as the database's `like` does, and on a nullable column, is filled |
| `NumberConstraint` | Integers, floats and `Decimal`, or an `Option` of one | is at least, is at most and equals, and with `nullable()`, is filled |
| `DateConstraint` | `Timestamp`, `civil::Date` and `civil::DateTime`, or an `Option` of one | is after, is before, is on a day, is in a month and is in a year, by days as a [date filter](#date-filters) reads them, and on a nullable column, is filled |
| `BooleanConstraint` | `bool` | is true |
| `SelectConstraint` | The columns a `Select` writes, with its `options` | is any of the chosen options, and with `nullable()`, is filled |
| `RelationshipConstraint::new(Post::comments)` | A relation of the model | has a related record |

Every operator has an inverse that keeps the records the operator doesn't, such as "does not contain" or "is false". A constraint is named after its column, or its relation, and `label` renames it, as `SelectConstraint::new(Subscriber::locale).label("Language")`. A constraint whose operators can't compare its column doesn't compile: a `NumberConstraint` on a `String` column fails with a message that lists the columns it takes.

**Limits.** A builder takes at most 100 rules, counting each rule inside its "or" blocks, and nests five levels deep, the builder's own rules being the first level. `max_rules` and `max_depth` lower either limit, and a depth of 1 offers no "or" block. The builder's buttons stop at the limits, and the server holds them too.

**The URL.** The builder reads `filter[builder]`, its rules keyed by their positions, so a builder can sit in a bookmark like any other filter:

```text
filter[builder][0][constraint]=email&filter[builder][0][operator]=ends_with&filter[builder][0][value]=@example.com
filter[builder][1][or][0][0][constraint]=status&filter[builder][1][or][0][0][operator]=is&filter[builder][1][or][0][0][value][]=pending
filter[builder][2][constraint]=confirmed_at&filter[builder][2][operator]=is_filled.inverse
```

An inverse operator ends in `.inverse`. The server applies a tree only as a whole: one that names a constraint or an operator the builder doesn't offer, holds a value its operator can't read, or goes past the builder's limits doesn't filter the list at all. A rule that the user hasn't finished, with an operator that reads a value it doesn't have yet, stays in the builder and leaves the URL until it says enough to filter.

The audience desk of The Forge builds the segments of its sponsors' reports from the subscribers' names, addresses, language and source, and from when they subscribed and confirmed:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{DateConstraint, QueryBuilder, SelectConstraint, Table, TextColumn, TextConstraint};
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
            .filters((QueryBuilder::new().label("Segment").constraints((
                TextConstraint::new(Subscriber::email),
                TextConstraint::new(Subscriber::first_name),
                SelectConstraint::new(Subscriber::status).options(SubscriberStatus::options()),
                SelectConstraint::new(Subscriber::locale)
                    .label("Language")
                    .options([("en", "English"), ("vi", "Vietnamese")]),
                DateConstraint::new(Subscriber::created_at).label("Subscribed"),
                DateConstraint::new(Subscriber::confirmed_at).label("Confirmed"),
            )),))
    }
}
# fn main() {}
```

## Layout

The first row of the table's toolbar holds the search, the Filters button when the table has one, and Columns. The filters never share that row, so it stays where it is however many of them are set.

**Where the filters show.** With up to three filters, a table shows them above its records, in a group named "Filters". With four or more, it puts them in a dropdown behind the Filters button, whose badge counts the filters that are active, and whose heading reads "Filters", with a Reset beside it while any filter is active. `.filters_layout(..)` chooses the place:

| `FiltersLayout` | The filters |
|---|---|
| `Dropdown` | In a dropdown behind the Filters button |
| `Modal` | In a modal behind the Filters button |
| `AboveContent` | Above the table |
| `AboveContentCollapsible` | Above the table, under a "Hide filters" button that folds them away |
| `BelowContent` | Below the table and its pagination |
| `BeforeContent` | In a sidebar before the table, at its start |
| `AfterContent` | In a sidebar after the table, at its end |
| `BeforeContentCollapsible` | In a sidebar before the table, which its "Hide filters" button folds away |
| `AfterContentCollapsible` | In a sidebar after the table, which its "Hide filters" button folds away |

A sidebar is a landmark named "Filters", beside the table from the `lg` breakpoint up and above it on a narrower screen. A collapsible layout opens with its filters shown, and its button reads "Show filters" while they are folded away.

**On a phone.** Below the `md` breakpoint, every layout puts the filters behind a button, which says how many apply, as "Filters (2)", and opens them in a sheet from the bottom of the screen. The chips of the active filters stay above the list.

## The filters form

Wherever they show, the filters form a grid, each filter with its label above its control. A checkbox or a switch has its label beside it, and the query builder takes the grid's whole width.

**Columns.** Above or below the table, the grid has two columns from the `sm` breakpoint up, and four from `lg` up. In a dropdown, a modal, a sheet or a sidebar, it has a single column. `.filters_form_columns(..)` sets the number of columns from each breakpoint up, and a dropdown widens to hold them side by side, 18 rem to a column. `.filters_form_width(Width::..)` gives a dropdown or a modal a width of its own, and `.filters_form_max_height(..)` caps the filters' height, as `"32rem"` or `"70vh"`, past which they scroll. A height that isn't a positive number of `px`, `rem`, `em`, `vh`, `dvh` or `svh` panics as the panel builds the table.

**Grids and sections.** `.filters_form_schema((..))` lays the form out in parts, a tuple of up to 8, each of which names the filters it holds:

- `FiltersGrid::new(columns)` puts its filters in columns of their own, as `FiltersGrid::new(1)` or a `Breakpoints`;
- `FiltersSection::new(heading)` puts its filters under a heading, with an optional `description`, in the form's columns or in `columns` of their own, and with `collapsible()`, under a heading that folds them away.

The filters that no part names follow the parts, in the form's columns. A part that names a filter the table hasn't, or one that another part names, fails the boot.

The posts list of The Forge keeps its six choices above the table, six to a row on a desk's screen and three to a row on a laptop's, and the reading time's form in a grid of two below them:

```rust
# use app::*;
use halogen::form::{Breakpoints, Form, TextInput};
use halogen::table::{FiltersGrid, FiltersLayout, Table, TernaryFilter, TextColumn};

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
            .filters_form_schema((FiltersGrid::new(Breakpoints {
                sm: Some(2),
                lg: Some(3),
                xl: Some(6),
                ..Breakpoints::default()
            })
            .filters(["published", "cover"]),))
    }
}
# fn main() {}
```

## Deferred filters

Filters beside the list, above, below or in a sidebar, apply as each changes: a choice visits the list at once, and a rule of the query builder or a custom filter's field waits until the user stops typing for half a second. Filters behind a button wait instead. They gather the user's changes until Apply, which counts them, as "Apply 3", and filters the list once with all of them, after which the dropdown, the modal or the sheet closes.

`.defer_filters()` makes the filters beside the list wait for Apply too, for a table whose list query is costly, or whose filters a user sets several at a time. `.without_deferred_filters()` applies each change at once behind a button as well.

The audience desk of The Forge builds a segment of several rules before it reads the list of a million readers, so its subscribers' filters sit in a collapsible sidebar and wait for Apply. Their status and the segment are always on, the other filters wait in the "Add filter" menu, and the form lays them out in two sections:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{
    DateFilter, FiltersLayout, FiltersSection, QueryBuilder, SelectConstraint, SelectFilter, Table, TernaryFilter,
    TextColumn, TextConstraint,
};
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
                    .default(SubscriberStatus::Subscribed)
                    .always_on(),
                TernaryFilter::new(Subscriber::confirmed_at).label("Confirmed").default(true),
                DateFilter::new(Subscriber::created_at).label("Subscribed"),
                QueryBuilder::new().label("Segment").always_on().constraints((
                    TextConstraint::new(Subscriber::email),
                    SelectConstraint::new(Subscriber::status).options(SubscriberStatus::options()),
                )),
            ))
            .filters_layout(FiltersLayout::BeforeContentCollapsible)
            .defer_filters()
            .filters_form_schema((
                FiltersSection::new("Subscription").filters(["status", "confirmed_at", "created_at"]),
                FiltersSection::new("Segment")
                    .description("Readers who match every rule, or any rule of an Or group.")
                    .collapsible()
                    .filters(["builder"]),
            ))
    }
}
# fn main() {}
```

## Active filters

Above the table, each active filter shows as a chip that removes it, such as "Stage: Draft, Ready" or "Subscribed from 2026-01-01". The chip of a query filter or of the query builder says its label, and a custom filter shows the chips that its `indicators` give. The Reset beside the chips clears the search and returns every filter to its default. Removing every chip one by one is different: it leaves the whole list, which then ignores even the defaults.

## The applied query

The list page's `query` prop reports what the list applied of the URL, and the search field, the sort, the page size, the page and the filters show that, rather than what the URL asked for:

- the sort, when it is by a column that the table sorts by, or by its default sort; any other sort is dropped, and the records keep the table's order;
- the page size, when the table offers it in `paginated(..)`, or else the table's default page size;
- the search, when the table searches;
- the filters that the table declares, a select filter with only the options that it offers, a custom filter only with values that its form's rules accept, and the list's tab;
- the page that the records show, which for a page past the last one is the last.

So `/admin/posts?sort=-password&per_page=100000` lists the posts in the table's order, ten to a page, and the list's controls say exactly that, instead of showing a sort and a page size that it never applied. The page's `filterIndicators` prop carries the chips of the custom filters that apply, by filter name.

Under an empty first page, the pagination below the table shows nothing. When the user turns a page through it, the table's top comes into view, and the focus moves to the table, once the page's records arrive.
