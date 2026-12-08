# Filters

- [Introduction](#introduction)
- [Available filters](#available-filters)
- [Options of every filter](#options-of-every-filter)
- [Ternary filters](#ternary-filters)
- [Select filters](#select-filters)
- [Date filters](#date-filters)
- [Trashed filters](#trashed-filters)
- [Query filters](#query-filters)
- [Custom filters](#custom-filters)
- [The query builder](#the-query-builder)
- [Layout](#layout)
- [The filters form](#the-filters-form)
- [Deferred filters](#deferred-filters)
- [Active filters](#active-filters)
- [The applied query](#the-applied-query)

## Introduction

A filter narrows a resource's list to the records that the user is after. The table lists its filters in `.filters((..))`: a tuple of up to 32 filters of any kinds, or an array or a `Vec` of one kind. Calls add up, each placing its filters after those already there, so a long set can be split across several calls.

Every filter is tied to something that the compiler or the boot checks: a column of the table's model, a relation of that model, a method of the resource that writes the query, the resource's trash, or, for the query builder, constraints over the model's columns and relations. The compiler rejects a filter over a column of another model, and a filter whose kind can't compare its column's type: a `TernaryFilter` over a `String` column fails with "a ternary filter can't split a column of type `String`".

The URL carries every filter's state, as `filter[name]`. A link such as `/admin/posts?filter[published]=1&filter[stage][]=draft` reopens the same filtered list for whoever follows it, from a bookmark or a colleague's message, and a [saved view](panel.md#saved-views) keeps the filters with the rest of the list's query. A value of several parts, such as a custom filter's fields or the query builder's rules, nests below the filter's key, as `filter[reading_time][min]=5`.

The server reads a `filter[..]` key only when it belongs to a declared filter, and a value only when that filter can use it. One filter receives at most 1,000 values, and a key nested more than 16 levels under the filter's name is dropped, so no query string grows into an unbounded condition. The server ignores everything else, and the list's controls report what it applied rather than what the URL asked for (see [The applied query](#the-applied-query)).

A table whose rows come from a `TableSource` rather than a model's query passes its filters' values to the source, by filter name, in the `SourceQuery` that the source reads. The source applies the filters that its `FILTERABLE` names, and the panel refuses to boot with a filter that it doesn't (see [Tables from other sources](testing.md#tables-from-other-sources)).

The Forge filters most of its lists. Its editors filter the posts by state, author and section, by whether readers answered them and by how long they take to read. Its moderators filter the comments queue by post, by the minute a comment arrived and by whether it sits in the trash. The audience desk filters the subscribers by status and by segments that it builds, the organisers filter the meetups by date, and the admins filter the staff by whether they verified their address. The samples on this page come from those lists.

## Available filters

| Filter | What it filters on | Options of its own |
|---|---|---|
| `TernaryFilter::new(Post::published)` | A `bool` or `Option<bool>` column on its value; any other `Option` column on whether it holds one | `placeholder`, `true_label`, `false_label`, `default(bool)` |
| `TernaryFilter::query("has_comments")` | No column: the resource's `#[ternary("has_comments")]` method, which receives yes, no or neither | as `TernaryFilter::new` |
| `SelectFilter::new(Post::stage)` | The columns that a `Select` writes | `options`, `placeholder`, `multiple`, `searchable`, `has_empty_option`, `empty_option_label`, `default(value)` |
| `SelectFilter::relationship(Post::category, Category::name)` | A relation, and a text column of its related model that titles each record | as `SelectFilter::new`, and `preload` |
| `DateFilter::new(Subscriber::created_at)` | A `Timestamp`, `civil::Date` or `civil::DateTime` column, or an `Option` of one | `time`, on a column that holds a time |
| `TrashedFilter::new()` | No column: the trash of a resource that soft-deletes its records | none |
| `QueryFilter::new("upcoming")` | No column: the resource's `#[filter("upcoming")]` method | `toggle`, `default()` |
| `QueryFilter::new("reading_time").schema(..)` | No column: the resource's `#[filter("reading_time")]` method, which receives the input of the filter's form | `indicators` |
| `QueryBuilder::new()` | The columns of its `TextConstraint`s, `NumberConstraint`s, `DateConstraint`s, `BooleanConstraint`s and `SelectConstraint`s, and the relations of its `RelationshipConstraint`s | `constraints`, `max_rules`, `max_depth` |

## Options of every filter

Every kind of filter takes these options, with the exceptions that each one names:

- `label` takes words or a key of the application's [catalog](panel.md#languages), and falls back on the filter's name in sentence case, as "Email verified at" or "Has comments". It stands over the filter's control, or beside a checkbox or a switch, and it is the control's accessible name.
- `name` changes the key that the filter reads from the URL. It defaults to the filter's column or relation, to `trashed` for a trashed filter, and to `builder` for a query builder. `QueryFilter::new` names its filter, which has no `name` method. The list's [tabs](columns.md#tabs) own the key `tab`, so a filter given that name panics as the panel builds the table.
- `always_on` keeps the filter on screen whatever the user does. Once one filter of a table is always on, the others show only while they filter the list, or once the user adds them from the "Add filter" menu below the filters.
- `default` filters the list whenever its URL sets no filter at all, as when the list first opens. Ternary, select and query filters take one, in the form that their sections show. Date, trashed and query builder filters take none.

A column hidden from the user takes its filter with it (see [Options of every column](columns.md#options-of-every-column)), and a query builder loses its constraints on that column, so nobody filters by what they may not read.

In a test, `filter(Post::published, true)` sets a filter by its typed column, and `filter_named("reading_time", json!({ "min": 5 }))` sets one by name with a JSON value (see [Visiting pages](testing.md#visiting-pages)).

## Ternary filters

A `TernaryFilter` asks a yes-or-no question, which the user may also leave open. It offers "All", "Yes" and "No", and `placeholder`, `true_label` and `false_label` put words that fit the question in their place. In the URL, `1` or `true` stands for yes and `0` or `false` for no. With `default(true)` the list opens on the yes records, and with `default(false)` on the no records.

**On a column.** `TernaryFilter::new` over a `bool` or `Option<bool>` column keeps the records that hold the chosen value, so no on a nullable flag finds `false` rather than null. Over any other nullable column, such as a post's cover, the question is whether the column holds a value at all: yes keeps the records that have one, and no those that don't. Any other value in the URL leaves the list unfiltered by it.

**On a condition of the resource's.** Some questions reach beyond a column, such as whether readers have answered a post, which only the post's comments know. `TernaryFilter::query("has_comments")` reads `filter[has_comments]` and leaves the answer to the resource's method marked `#[ternary("has_comments")]`. The method receives the list's query, the user and the choice as an `Option<bool>`: `Some(true)` for yes, `Some(false)` for no, and `None` while the question is open or the URL holds a value that is neither. It returns the narrowed query. It runs on every list query, so its `None` arm says what the open question keeps, which is usually every record. `#[halogen::resource]` pairs the filters with their methods: a `TernaryFilter::query` whose name no `#[ternary]` method carries, or a `#[ternary]` method that no filter applies, fails the boot.

The posts list of The Forge asks whether a post is published, whether it has a cover, and whether readers have answered it. An editor follows up the posts that drew comments, or nudges the ones still waiting for their first. A comment in the [trash](#trashed-filters) doesn't count as an answer:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TernaryFilter, TextColumn};
use laravel::db::Builder;

use crate::models::{Comment, Post, PostPolicy, User};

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
                TernaryFilter::query("has_comments").label("Has comments"),
            ))
    }

    /// "Has comments": the posts that readers answered, or with no, those still waiting for a first
    /// comment, without the comments in the trash.
    #[ternary("has_comments")]
    fn has_comments(query: Builder<Post>, _user: &User, value: Option<bool>) -> Builder<Post> {
        match value {
            Some(true) => query.has_where(Post::comments, Comment::deleted_at.is_null()),
            Some(false) => query.doesnt_have_where(Post::comments, Comment::deleted_at.is_null()),
            None => query,
        }
    }
}
# fn main() {}
```

## Select filters

A `SelectFilter` offers choices and keeps the records whose column equals the one picked. It works on any column that a form's `Select` can write, and decodes the URL's value as that column's type, so `filter[views]=3` compares a numeric column with the number 3. `options` supplies the choices as `(value, label)` pairs, an enum's `Stage::options()` among them, and only those values filter from then on. `placeholder` names the choice that keeps everything, "All" by default. `default(value)` sets the choice in effect until the user changes it: the subscribers list opens on the subscribed readers through `default(SubscriberStatus::Subscribed)`.

**Several choices.** `multiple()` lets the user tick several options, sent as `filter[stage][]=draft&filter[stage][]=ready` or as `filter[stage][0]=draft&filter[stage][1]=ready`, and keeps every record that matches one of them. Its `default` takes a list of values. Every option shows a checkbox, and the trigger names the option picked, or counts them when there are several, as "2 selected".

**No value.** `has_empty_option()` puts a first choice that finds the records whose column is empty, or whose relation relates nothing, and the URL names it `__empty`. It reads "None", or the words of `empty_option_label`. One list query can't ask for some values and for none at once, so `multiple` and `has_empty_option` exclude each other, and a table with both panics as the panel builds it.

**Long lists of choices.** Eight choices or more come with a search field at the top of the list, which narrows them with each letter typed, and `searchable()` adds that field to a shorter list too. Past a hundred choices, the list draws only the rows in sight, whether the user scrolls or walks it with the arrow keys. A phone opens a searching filter in a sheet the height of the screen, which keeps the choices clear of the keyboard, and a screen reader announces its trigger as the filter's label followed by the choice that it shows.

**Relationships.** `SelectFilter::relationship(Post::category, Category::name)` picks related records rather than values. It is named after the relation, reads the key of the picked record, as `filter[category]=3`, and keeps the records that the relation ties to it. The second argument, a text column of the related model, titles the choices, and a column of any other model fails to compile.

The filter offers what the panel's resource for the related model shows the user: the records inside that resource's `query` scope, and nothing at all to a user whom its `view_any` refuses, or in a panel that has no such resource. A related resource that soft-deletes its records leaves its trash out of the choices. The page brings the first 50 records in title order. When there are more, the filter asks the server as the user types, and shows those 50 until then. A `searchable()` relationship filter asks the server from the start, and its page brings no records at all unless `preload()` asks for the first ones. That is how the comments queue at The Forge offers every post of the magazine without reading one as it opens. Once records are picked, the chip shows their titles, read in a single query however many there are.

The posts list of The Forge filters by stage, author and section, and lists the posts that no section holds as "Uncategorized". Seven sections and "Uncategorized" make eight choices, so the category filter opens under a search field:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{SelectFilter, Table, TextColumn};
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
                    .preload()
                    .has_empty_option()
                    .empty_option_label("Uncategorized"),
            ))
    }
}
# fn main() {}
```

## Date filters

A `DateFilter` asks for a span of days and keeps the records inside it, its first and last days included. Either end may stay open, for everything since a day or everything up to one. A single calendar picks both ends, and its From and Until fields take them typed. Beside the calendar, its Ranges offer today, yesterday, the last 7 days, the last 30 days, this month, last month and this year, reckoned in the user's [time zone](panel.md#time-zones). The fields sit in a row when the filter's own width holds both and stack when it doesn't, as in a popover or on a phone.

In the URL, the span is `from..until` with either side empty for an open end, as `filter[created_at]=2026-01-01..2026-01-31` or `filter[created_at]=..2026-01-31`. The filter ignores a value without the two dots, an end that isn't a date, and a span open at both ends.

The column decides where a day begins and ends:

- a `Timestamp` column's days run from midnight to midnight in the user's time zone, so the filter keeps exactly the records that the list shows on those days, wherever the user's browser is;
- a `civil::Date` column compares its dates with the days as they are;
- a `civil::DateTime` column keeps the wall days that it stores, with no time zone applied.

**Times.** `time()` puts a time of day beside each end, to the minute, for a column that stores one. The URL appends it to the day after a `T`, as `filter[created_at]=2026-01-01T09:00..2026-01-01T17:30`, and the span then starts with the first minute's first moment and closes with the last minute's last. An end given as a day alone still spans the whole day. A `Timestamp` column takes the times in the user's time zone, and a `civil::DateTime` column takes them as wall times. Dates carry no time, so `time()` over a `civil::Date` column panics as the panel builds the table, and a filter without `time()` treats an end with a time as invalid.

The audience desk of The Forge compares last month's sign-ups with this month's through the subscribers' "Subscribed" filter, `DateFilter::new(Subscriber::created_at).label("Subscribed")`. When spam arrives in a burst, the moderators narrow the comments to the minutes that it came in, read in their own time zone:

```rust,standalone_crate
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

## Trashed filters

A resource that [soft-deletes](actions.md#soft-deletes) its records moves the records that it deletes to the trash rather than out of the database, and its list leaves them out. `TrashedFilter::new()` brings them back into view. It asks which part of the trash the list shows, as a ternary filter does, with three choices in the panel's words:

| Choice | In the URL | Lists |
|---|---|---|
| "Without deleted records" | No value, or one that is neither of the others | The records outside the trash, as the list does until the user picks another choice |
| "With deleted records" | `filter[trashed]=1` or `true` | Every record, the trash included |
| "Only deleted records" | `filter[trashed]=0` or `false` | The trash alone |

The filter is named `trashed` and labelled "Trashed", unless `label` names what the trash holds. Its chip reads as its choice does, as "Deleted comments: Only deleted records".

The filter has no column of its own: the resource's `soft_deletes` column decides what the trash holds. A resource that deletes its records for good refuses the filter at boot, with a message that names the argument to add. The filter takes every option of every filter but `default`, since a list always opens without its trash. A record that it lists from the trash offers the built-in Restore and Force delete to the users whom the policy's `restore` and `force_delete` allow, and doesn't offer Delete (see [Soft deletes](actions.md#soft-deletes)).

A moderator of The Forge who deletes a fair comment by mistake leaves it to an editor, who finds it under "Deleted comments", "Only deleted records", and restores it:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, Textarea};
use halogen::table::{Table, TextColumn, TrashedFilter};

use crate::models::{Comment, CommentPolicy};

#[halogen::resource(
    model = Comment,
    policy = CommentPolicy,
    record_title_attribute = Comment::author_name,
    soft_deletes = Comment::deleted_at
)]
impl CommentResource {
    fn form(form: Form<Comment>) -> Form<Comment> {
        form.components((Textarea::new(Comment::body).required(),))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table
            .columns((TextColumn::new(Comment::body).searchable(),))
            .filters((TrashedFilter::new().label("Deleted comments"),))
    }
}
# fn main() {}
```

## Query filters

Some questions are answered by a query rather than by a column, such as "my posts" or "meetups still to come". A `QueryFilter` hands them to the resource. `QueryFilter::new("upcoming")` reads `filter[upcoming]`, and while it holds `1` or `true`, the list's query goes through the resource's method marked `#[filter("upcoming")]`. The method receives the query, the user and the raw value, a `FilterValue`, and returns the narrowed query. On screen the filter is a checkbox with its label beside it, or a switch with `toggle()`, and `default()` switches it on for a list whose URL sets no filter. Its chip above the list is its label.

`#[halogen::resource]` pairs each filter with its method. A `QueryFilter::new` in `table()` whose name no `#[filter]` method carries fails to compile, with an error that spells out the method to add, and a `#[filter]` method that no filter applies fails the boot.

The posts list's "My posts" switch keeps the user's own posts this way. The organisers of The Forge plan ahead, so their meetups list shows only the meetups to come until they turn its switch off:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{FilterValue, QueryFilter, Table, TextColumn};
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

A query filter that needs more than on or off, such as a range of minutes, asks for its value with a form. `.schema(|form: Form<I>| ..)` builds the form over an input type that derives `halogen::Input`, as an action's modal does, with the same fields and the same rules. The form's fields go into the URL under the filter's name, as `filter[reading_time][min]=5&filter[reading_time][max]=10`.

The server checks the fields against their rules before the resource's `#[filter]` method runs, and the method receives the typed input, `&I`, in place of a `FilterValue`. Values that break the rules don't filter at all: the list treats the filter as unset, as it does any key that it can't read, and leaves it out of the [applied query](#the-applied-query). A form has no on state, so `schema` together with `toggle()` or `default()` panics as the panel builds the table.

**Chips.** The chip of a custom filter shows its label. `.indicators(|input: &I| ..)` gives chips that say what the input keeps. The closure receives the validated input and returns a list of `Indicator`s, one chip each:

- `Indicator::new(label)` is a chip without a button, so the filter clears only through Reset or its form;
- `.removable()` gives the chip a button that clears the whole filter;
- `.removing(I::field)` gives the chip a button that empties one field of the form and keeps the others.

`indicators` reads the input of the form that `schema` builds, so it comes after `schema` and takes the same input type, or the table panics as the panel builds it. Where the filters apply as they change, the list waits for the user to stop typing in a custom filter's fields before it filters (see [Deferred filters](#deferred-filters)).

The editors of The Forge fill a newsletter's slots with a quick read or a weekend long read. The posts list asks for the bounds of the reading time, in minutes, and shows a chip for each bound that clears that bound alone. The form's `columns(2)` sets its two fields side by side wherever the filter's place holds two columns of 14 rem, and one above the other in a narrow popover:

```rust,standalone_crate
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

A `QueryBuilder` lets the user write the filter. The user adds rules, which a record must all match, and "or" blocks. An "or" block holds groups of rules, and a record matches it when it matches every rule of at least one group. Each rule picks a constraint, an operator, and a value for the operators that read one, under the builder's Field, Condition and Value.

`.constraints((..))` supplies the constraints, as a tuple of up to 16 of mixed types, or as an array or a `Vec` of one type. Each constraint is bound to a column or a relation of the table's model, and offers the operators that the column's type can compare:

| Constraint | Columns | Operators |
|---|---|---|
| `TextConstraint` | `String` or `Option<String>` | contains, starts with, ends with and equals, ignoring case as the database's `like` does, and on a nullable column, is filled |
| `NumberConstraint` | Integers, floats and `Decimal`, or an `Option` of one | is at least, is at most and equals, and with `nullable()`, is filled |
| `DateConstraint` | `Timestamp`, `civil::Date` and `civil::DateTime`, or an `Option` of one | is after, is before, is on a day, is in a month and is in a year, by days as a [date filter](#date-filters) reads them, and on a nullable column, is filled |
| `BooleanConstraint` | `bool` | is true |
| `SelectConstraint` | The columns a `Select` writes, with its `options` | is any of the chosen options, and with `nullable()`, is filled |
| `RelationshipConstraint::new(Post::comments)` | A relation of the model | has a related record |

Each operator comes with its inverse, which keeps the records that the operator rejects, such as "doesn't contain", "is false", "is blank" or "has none".

**Names and operators.** The builder calls a constraint by its column's or relation's name, unless `label` gives another, as `SelectConstraint::new(Subscriber::locale).label("Language")`. Two constraints with one name panic as the panel builds the table. A text, number or date constraint offers every operator that fits its column, and `.operators([..])` narrows them to the ones listed, in that order, typed as `TextOperator`, `NumberOperator` or `DateOperator`, as `TextConstraint::new(Subscriber::email).operators([TextOperator::EndsWith, TextOperator::Equals])`. An empty list panics, and so does an operator that the column can't take, such as `IsFilled` on a column that never holds null. A constraint over a column type that it can't compare doesn't compile: a `NumberConstraint` over a `String` column fails with a message that lists the columns it takes.

**Limits.** A builder holds up to 100 rules, the rules inside "or" blocks included, and nests up to five levels, its top-level rules being the first. `max_rules` and `max_depth` set lower limits. A depth of 1 leaves out the "or" blocks, and a limit of 0 or one above the default panics. The builder keeps the user within the limits: its Add rule buttons switch off once the rules run out, with "At most 100 rules" beside them, and it offers "or" blocks only where they may nest. The server enforces the same limits.

**The URL.** A builder's rules go into `filter[builder]`, each keyed by its position, so a segment can be bookmarked or shared like any filtered list:

```text
filter[builder][0][constraint]=email&filter[builder][0][operator]=ends_with&filter[builder][0][value]=@example.com
filter[builder][1][or][0][0][constraint]=status&filter[builder][1][or][0][0][operator]=is&filter[builder][1][or][0][0][value][]=pending
filter[builder][2][constraint]=confirmed_at&filter[builder][2][operator]=is_filled.inverse
```

The `.inverse` suffix marks an inverse operator. The server takes the tree whole or not at all. When a rule names a constraint or an operator that the builder lacks, carries a value that its operator can't read, or the tree exceeds the limits, the builder doesn't filter the list, and no part of the tree reaches the database. A rule still being written, whose operator waits for a value, stays on screen and out of the URL until it can filter.

The audience desk of The Forge builds the segments of its sponsors' reports before an issue goes out. It segments the subscribers by address and name, by status, by language and by where they subscribed from, and by when they subscribed and confirmed. One segment is the readers whose first name starts with "an" and who are pending or read the Vietnamese edition:

```rust,standalone_crate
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
                TextConstraint::new(Subscriber::last_name),
                SelectConstraint::new(Subscriber::status).options(SubscriberStatus::options()),
                SelectConstraint::new(Subscriber::locale)
                    .label("Language")
                    .options([("en", "English"), ("vi", "Vietnamese")]),
                SelectConstraint::new(Subscriber::source)
                    .label("Subscribed from")
                    .options([("website", "Website"), ("panel", "Panel"), ("import", "Import")]),
                DateConstraint::new(Subscriber::created_at).label("Subscribed"),
                DateConstraint::new(Subscriber::confirmed_at).label("Confirmed"),
            )),))
    }
}
# fn main() {}
```

## Layout

A list's toolbar is one row at every width. The search comes first, then the list's toolbar actions, which move into a "More" menu as the row narrows, then a Filters button and a View button. View opens the list's labelled "Sort by" and "Group by" selects, the column manager and the saved views. No filter ever moves into the row, so it holds the same controls whatever the number of filters, and while records are selected, the [selection bar](actions.md#the-selection-bar) takes its place.

**Where the filters show.** Unless the table chooses another place, the filters wait behind the Filters button, whose badge counts the filters in effect. The button opens a popover headed "Filters", with a Reset beside the heading once a filter applies, and on a phone the popover is a sheet that rises from the bottom of the screen. The list keeps its whole width for its records, and its first row shows above the fold. `.filters_layout(..)` chooses another place, for a list whose people work through its filters all day:

| `FiltersLayout` | The filters |
|---|---|
| `Dropdown` | In a popover behind the Filters button, the default |
| `Modal` | In a modal behind the Filters button, under the same heading and Reset |
| `AboveContent` | Above the table |
| `AboveContentCollapsible` | Above the table, under a "Hide filters" button that folds them away |
| `BelowContent` | Below the table and its pagination |
| `BeforeContent` | In an aside before the table, at its start |
| `AfterContent` | In an aside after the table, at its end |
| `BeforeContentCollapsible` | In an aside before the table, which its "Hide filters" button folds away |
| `AfterContentCollapsible` | In an aside after the table, which its "Hide filters" button folds away |

**By the list's width.** Each layout that sets the filters beside the records needs room for them, and the list measures its own width rather than the window's, so a list beside a docked sidebar, in a narrow content area or on a tablet gets what fits its region. The filters above or below the table show once the list is 48 rem wide (the `3xl` container size), and an aside, 20 rem wide, once the list is 56 rem wide (`4xl`). In a narrower list, the layout gives way to the Filters button and its popover, and the chips of the filters in effect stay under the toolbar. An aside is a "Filters" landmark for screen readers. A collapsible layout starts unfolded, and its button reads "Show filters" while the filters are folded away.

**On a narrow list.** Below 28 rem (`md`), as on a phone, the Filters button joins View: the View button counts the filters in effect, and opens the filters first, above the sort, the group and the columns, in a sheet from the bottom of the screen. The moderators of The Forge work the comments queue on their phones this way, where filters beside the list would leave no room for the comments.

**Loading.** A list loads its filters' controls only when it draws them. The filters beside a list come from a chunk of their own, which loads with the first list that shows them, and a placeholder as tall as a row of filters holds their place until then. The popover, the modal and the sheet behind the Filters button load the same way, and the button stays disabled until they have. The date filter's calendar, the query builder, a custom filter's form, a select filter's searching list and the "Add filter" menu each load with the first list that has one, so a list's page carries only the filters that it uses.

The Forge's staff list keeps its seven columns at the page's full width. An admin rarely looks for the staff who haven't verified their address, so its one filter waits behind the Filters button. The table names that layout although it is the default, so that whoever changes the list sees where its filter shows:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{FiltersLayout, Table, TernaryFilter, TextColumn};

use crate::models::{User, UserPolicy};

#[halogen::resource(model = User, policy = UserPolicy, slug = "staff", record_title_attribute = User::name)]
impl StaffResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((TextInput::new(User::name).required(),))
    }

    fn table(table: Table<User>) -> Table<User> {
        table
            .columns((TextColumn::new(User::name).sortable().searchable(),))
            .filters([TernaryFilter::new(User::email_verified_at)
                .name("verified")
                .label("Email verified")])
            .filters_layout(FiltersLayout::Dropdown)
    }
}
# fn main() {}
```

## The filters form

In every layout, the filters sit in a grid with each label above its control. A checkbox's or a switch's label sits beside it, and the query builder spans the grid's whole width.

**Columns.** The filters take as many of four columns as keep 14 rem each in the place they show in: one in a popover, a sheet or an aside, two in a modal, and up to four above or below a wide table. `.filters_form_columns(..)` sets another count. A bare number, as `filters_form_columns(3)`, follows the same rule: it gives three columns where the filters' place is 42 rem wide (the `2xl` container size), two from 28 rem (`md`), and one below. `Responsive` sets the count at each container size, as `Responsive::new(1).at(ContainerSize::Sm, 2).at(ContainerSize::Lg, 4)`, with `Responsive` and `ContainerSize` from `halogen::table`. The [layout of a form](fields.md#layouts) explains the sizes.

**Size.** `.filters_form_width(Width::..)` sets the width of the popover or the modal. Without it, a popover is `Width::Small`, 24 rem, unless `filters_form_columns` sets columns, when it grows as wide as its most columns need, and a modal is `Width::Large`. Either stays within the window. `.filters_form_max_height(..)`, as `"32rem"` or `"70vh"`, limits how tall the filters grow before they scroll. Anything but a positive length in `px`, `rem`, `em`, `vh`, `dvh` or `svh` panics as the panel builds the table.

**Grids and sections.** `.filters_form_schema((..))` arranges the form in parts, as a tuple of up to 8, or as an array or a `Vec` of one kind. Each part lists the names of its filters, in the order that it shows them:

- `FiltersGrid::new(columns)` gives its filters columns of their own: a number, of which the filters' place shows as many as keep 14 rem each, as `FiltersGrid::new(2)`, or a `Responsive` of them;
- `FiltersSection::new(heading)` puts its filters under a heading, with an optional `description` below it, in the form's columns or in `columns` of their own. With `collapsible()`, the heading folds them away.

The filters that no part names come after the parts, in the form's columns. A part with none of its filters on screen is left out. The boot fails when a part names a filter that the table lacks, or one that an earlier part already placed.

The editors of The Forge combine several of the posts list's eight filters at once, so the list opens them in a modal, `Width::FourExtraLarge` wide, rather than a popover, and the weekly chart and the first posts stay above the fold. In the modal, the six choices sit three to a row, in two rows of two on a tablet held upright and one above another on a phone, and "Has comments" sits below them beside the two fields of the reading time, in a grid of two:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{
    ContainerSize, FilterValue, FiltersGrid, FiltersLayout, QueryFilter, Responsive, SelectFilter, Table,
    TernaryFilter, TextColumn, Width,
};
use halogen::{HasOptions, Input};
use laravel::db::Builder;
use serde::{Deserialize, Serialize};

use crate::models::{Category, Comment, Post, PostPolicy, Stage, User};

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
            .filters((
                TernaryFilter::new(Post::published),
                TernaryFilter::new(Post::cover).label("Cover"),
                SelectFilter::new(Post::stage).options(Stage::options()).multiple(),
                SelectFilter::relationship(Post::user, User::name).label("Author"),
                SelectFilter::relationship(Post::category, Category::name).label("Category"),
                QueryFilter::new("mine").label("My posts").toggle(),
                TernaryFilter::query("has_comments").label("Has comments"),
                QueryFilter::new("reading_time")
                    .label("Reading time")
                    .schema(|form: Form<ReadingTime>| {
                        form.columns(2).components((
                            TextInput::new(ReadingTime::min).label("From").integer().min_value(1),
                            TextInput::new(ReadingTime::max).label("To").integer().min_value(1),
                        ))
                    }),
            ))
            .filters_layout(FiltersLayout::Modal)
            .filters_form_width(Width::FourExtraLarge)
            .filters_form_schema((
                FiltersGrid::new(
                    Responsive::new(1)
                        .at(ContainerSize::Sm, 2)
                        .at(ContainerSize::Xl3, 3)
                        .at(ContainerSize::Xl6, 6),
                )
                .filters(["published", "cover", "stage", "user", "category", "mine"]),
                FiltersGrid::new(2).filters(["has_comments", "reading_time"]),
            ))
    }

    #[filter("mine")]
    fn mine(query: Builder<Post>, user: &User, _value: &FilterValue) -> Builder<Post> {
        query.filter(Post::user_id.eq(user.id))
    }

    #[ternary("has_comments")]
    fn has_comments(query: Builder<Post>, _user: &User, value: Option<bool>) -> Builder<Post> {
        match value {
            Some(true) => query.has_where(Post::comments, Comment::deleted_at.is_null()),
            Some(false) => query.doesnt_have_where(Post::comments, Comment::deleted_at.is_null()),
            None => query,
        }
    }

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

## Deferred filters

Filters that sit beside the list, above, below or in an aside, are live. Picking a choice reloads the list at once, and typing in a query builder's rule or a custom filter's field reloads it half a second after the last keystroke. Filters behind a button wait instead, in the popover, the modal, the sheet or a narrow list's View. Their changes collect until the user presses Apply. The button counts them, as "Apply 3", which screen readers read as "3 changes", and it stays disabled while there are none. Apply reloads the list once for all of them and closes what it sits in.

`.defer_filters()` makes the filters beside the list wait for Apply too, which suits a costly list query, or filters that people set several at a time. `.without_deferred_filters()` makes the filters behind a button live, in the sheet and the View too.

The audience desk of The Forge builds a segment of several rules before it reads a list of a million readers, so the subscribers' filters sit in a collapsible aside and wait for Apply. The status and the segment are always on, while Confirmed and Subscribed wait in the "Add filter" menu until they filter. The form lays the filters out in a "Subscription" and a "Segment" section:

```rust,standalone_crate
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

Each filter in effect has a chip under the toolbar, whichever layout the table chose. The chip's button removes the filter, and a screen reader announces it as "Remove" followed by the chip's words. The chip says what the filter keeps:

- a ternary or a select filter shows its label and its choices, as "Stage: Draft, Ready" or "Has comments: Yes";
- a trashed filter shows its label and its choice, as "Deleted comments: Only deleted records";
- a date filter shows its span, as "Subscribed from 2026-01-01", "Received until 2026-01-31" or "Received: 2026-01-01 09:00 – 2026-01-01 17:30";
- a query filter and the query builder show their labels;
- a custom filter shows the chips of its `indicators`, each with or without a button as the indicator decides.

Reset sits beside the chips, and beside the "Filters" heading of the popover, the modal, the sheet and the View. It empties the search and the column searches and puts every filter back to its default. Removing the chips one by one ends elsewhere: the list then shows every record, without even the defaults.

## The applied query

The list page's `query` prop tells the page what the list applied. The search fields, the sort, the group, the page size, the page and the filters show that rather than the URL's request:

- each sort level whose column the table sorts by, or which belongs to its default sort; other levels drop out, and when none remain, the records follow the table's own order;
- the group, when it is one of the table's groups;
- the page size when `paginated(..)` lists it, and the table's default size for any other;
- the search when the table has one, and each column search whose column is searched on its own;
- the filters that the table declares, with only the offered options of a select filter and only the values of a custom filter that its form's rules accept, and the list's tab;
- the page that the records come from, so a request beyond the last page reports the last.

For `/admin/posts?sort=-password&per_page=100000`, the list shows the posts in the table's order at ten a page, and its controls report exactly that, never a sort or a page size that didn't take effect. A [saved view](panel.md#saved-views) goes through the same checks each time it applies, so a view that names a filter that the table has since dropped applies without it. The `filterIndicators` prop carries the chips of the custom filters in effect, keyed by filter name.

A list whose first page is empty has no pagination below it. A page turned through the pagination scrolls the table's top into view, and the focus moves to the table once the page's records arrive.
