---
title: Searching
description: Choose what the search box looks through and keep it fast on large tables.
---

## Introduction

To add a search box to your [table](index.md), call :rust[`searchable`]:go[`Searchable`]:php[`searchable`] on the columns you want to search. Here, your team can find an order by its number or its customer's name:

::include[../../rust/examples/shop/docs/tables/src/search/mod.rs#tables/search/1]{meta='title="src/admin/resources/orders.rs" preview="A Search by Number or Customer box above orders 10263, 10264 and 10265 with their customers and totals."'}

::include[../../go/examples/shop/docs/tables/search/admin/resource.go#tables/search/1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Tables/Searching/OrderResource.php#tables/search/1]{meta='title="app/Admin/OrderResource.php"'}

The search looks for text anywhere in a value, so "264" finds order 10264. It ignores capital letters and, on most databases, [accents](#accents-and-capital-letters).

Your team may press `/` to go to the search box and `Esc` to empty it.

:rust[Only a column that holds text can be searchable. To search a number or a date, [pass its field to the table](#searching-fields-without-a-column). Your team must then type the whole value.]:go[You may also search numbers and dates. Halogen looks for the typed text inside those values too.]:php[You may also search numbers and dates. Halogen looks for the typed text inside those values too.]

## Searching several words

By default, Halogen looks for each word on its own, and every word must match somewhere. For example, "carter 10263" finds order 10263 when its customer is Ethan Carter. To keep some words together, your team may put them in double quotes.

To always look for the whole phrase, use :rust[`without_split_search_terms`]:go[`WithoutSplitSearchTerms`]:php[`withoutSplitSearchTerms`]:

::include[../../rust/examples/shop/docs/tables/src/search/mod.rs#tables/search/2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/admin/orders.go#tables/search/2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/searching.php#tables/search/2]{meta='title="app/Admin/OrderResource.php"'}

Halogen reads the first 1,000 characters of a search. If it holds more than 50 words, Halogen looks for the whole phrase.

## Searching fields without a column

You may search a field that your table doesn't show. Pass the fields to :rust[`searchable`]:go[`Searchable`]:php[`searchable`] on the table itself:

::include[../../rust/examples/shop/docs/tables/src/search/mod.rs#tables/searching/extra-fields]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/admin/orders.go#tables/searching/extra-fields]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/searching.php#tables/searching/extra-fields]{meta='title="app/Admin/OrderResource.php"'}

The table still searches its own searchable columns.

### Searching a related record's column [#search-a-related-records-column]

You may also search a field of a related record:rust[ by passing the relationship and the field together]:go[ by pointing at it through the relationship]:php[ by passing the relationship and the field together]. In this example, your team can find an order by its customer's email address:

::include[../../rust/examples/shop/docs/tables/src/search/mod.rs#tables/search/7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/admin/orders.go#tables/search/7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/searching.php#tables/search/7]{meta='title="app/Admin/OrderResource.php"'}

:::rust
A tuple may hold up to 32 fields and relationships.
:::

:::go
The relationship can't be a morph-to, since its records come from several tables.
:::

:::php
The relationship can't be a morph-to, since its records come from several tables.
:::

If the table shows the related field, make its [relationship column](relationship-columns.md) searchable instead.

## Giving a column its own search box

If one search box finds too much, you may give a column its own using :rust[`searchable_individually`]:go[`SearchableIndividually`]:php[`searchableIndividually`]:

::include[../../rust/examples/shop/docs/tables/src/search/mod.rs#tables/search/6]{meta='title="src/admin/resources/customers.rs" preview="A Search by Phone box above two more, Search by Email and Search by Phone, over two customers’ emails and phones."'}

::include[../../go/examples/shop/docs/tables/search/admin/customers.go#tables/search/6]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/searching.php#tables/search/6]{meta='title="app/Admin/CustomerResource.php"'}

By default, the main search box still searches the column. To keep a column out of the main box, add :rust[`without_global_search`]:go[`WithoutGlobalSearch`]:php[`withoutListSearch`], as the email column does.

## Customizing the search box

If the box searches one or two columns, its placeholder names them. You may write your own using :rust[`search_placeholder`]:go[`SearchPlaceholder`]:php[`searchPlaceholder`]:

::include[../../rust/examples/shop/docs/tables/src/search/mod.rs#tables/search/3]{meta='title="src/admin/resources/orders.rs" preview="A Search by order number or note box above orders 10263, 10264 and 10265 with their notes."'}

::include[../../go/examples/shop/docs/tables/search/admin/worded.go#tables/search/3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/searching.php#tables/search/3]{meta='title="app/Admin/OrderResource.php"'}

### Choosing when the search runs

By default, the table searches 500 milliseconds after the last key. You may change this delay using :rust[`search_debounce`]:go[`SearchDebounce`]:php[`searchDebounce`]:

::include[../../rust/examples/shop/docs/tables/src/search/mod.rs#tables/searching/debounce]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/admin/worded.go#tables/searching/debounce]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/searching.php#tables/searching/debounce]{meta='title="app/Admin/OrderResource.php"'}

If a search takes a while, you may wait until the user has finished typing. With :rust[`search_on_blur`]:go[`SearchOnBlur`]:php[`searchOnBlur`], the table searches when the user presses `Enter` or leaves the box:

::include[../../rust/examples/shop/docs/tables/src/search/mod.rs#tables/searching/on-blur]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/admin/worded.go#tables/searching/on-blur]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/searching.php#tables/searching/on-blur]{meta='title="app/Admin/OrderResource.php"'}

## Accents and capital letters

Your team doesn't need to type accents, so "pho" finds "Phở". How this works depends on your database:

- MySQL and MariaDB do this on their own. They compare one letter with one letter, so "strasse" doesn't find "Straße".
- PostgreSQL needs its `unaccent` extension. Your application may add it, or [the person who runs the database](../reference/databases.md#turning-on-accents-in-postgresql).
- :rust[SQLite ignores the case of the letters A to Z only, and tells accents apart.]:go[SQLite ignores the case of the letters A to Z only, and tells accents apart.]:php[SQLite needs nothing from you. Halogen gives it a comparison written in PHP.]

You may enable the PostgreSQL extension in a migration:

::include[../../rust/examples/shop/docs/tables/src/search/mod.rs#tables/search/4]{meta='title="database/migrations/0001_01_01_000002_create_unaccent_extension.rs"'}

::include[../../go/examples/shop/database/migrations/create_unaccent_extension.go#tables/search/4]{meta='title="database/migrations/create_unaccent_extension.go"'}

::include[../../php/examples/shop/database/migrations/0001_01_01_000009_enable_unaccent.php#tables/search/4]{meta='title="database/migrations/0001_01_01_000009_enable_unaccent.php"'}

If capital letters and accents matter in a column, such as one that holds codes, use :rust[`without_search_folding`]:go[`WithoutSearchFolding`]:php[`withoutSearchFolding`]:

::include[../../rust/examples/shop/docs/tables/src/search/mod.rs#tables/search/5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/search/admin/products.go#tables/search/5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/searching.php#tables/search/5]{meta='title="app/Admin/ProductResource.php"'}

## Searching large tables

By default, the database reads every row to answer a search. If your searches become slow, you may choose a search mode that uses an index:

| To search for | Use |
|---|---|
| Part of a name, an email address or a code | [Trigram](#trigram), on PostgreSQL |
| Words in longer text | [Full text](#fulltext) |
| Anything, when you already run a search engine | [Your engine](#engine) |

Pass the mode to :rust[`search_mode`]:go[`SearchMode`]:php[`searchMode`]. The default is :rust[`SearchMode::Contains`]:go[`schema.SearchModeContains`]:php[`SearchMode::Contains`].

### Trigram search [#trigram]

A trigram index helps PostgreSQL find part of a value without reading the whole table. The results are the same as in the default mode:

::include[../../rust/examples/shop/docs/tables/src/search/mod.rs#tables/search/8]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/tables/search/admin/customers.go#tables/search/8]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/searching.php#tables/search/8]{meta='title="app/Admin/CustomerResource.php"'}

Then, create the index in a migration. The `immutable_unaccent` function lets the index ignore accents, as the search does:

::include[../../rust/examples/shop/docs/tables/src/search/mod.rs#tables/search/9]{meta='title="database/migrations/2026_12_10_000001_index_customers_email_trigram.rs"'}

::include[../../go/examples/shop/docs/tables/search/migrations/index_customers_email_trigram.go#tables/search/9]{meta='title="database/migrations/index_customers_email_trigram.go"'}

::include[../../php/examples/shop/docs/database/samples/2026_12_24_000003_index_customers_email_trigram.php#tables/search/9]{meta='title="database/migrations/2026_12_24_000003_index_customers_email_trigram.php"'}

Create an index like this for each column you search. `ANALYZE` tells PostgreSQL what the index holds, and until it runs, the database may not use the index. On other databases, this mode works like the default one.

The command palette and a [relationship select](../forms/relationship-select.md) use the same indexes when they search these columns.

### Full-text search [#fulltext]

Full-text search looks for words and puts the best matches first, until the user sorts the table. :rust[It finds]:go[It finds]:php[On PostgreSQL, MySQL and MariaDB, it finds] a word by its start, so "head" finds "headphones" and "phones" doesn't. A quoted phrase, such as "head phones", matches whole words. On PostgreSQL the search also knows the language, so "running" finds "run". You may set the language using :rust[`search_language`]:go[`SearchLanguage`]:php[`searchLanguage`]:

::include[../../rust/examples/shop/docs/tables/src/search/mod.rs#tables/search/10]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/search/admin/products.go#tables/search/10]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/searching.php#tables/search/10]{meta='title="app/Admin/ProductResource.php"'}

The default language is `english`, and only PostgreSQL uses it. It compares the roots of words, and "plan" is the root of "planning". A search for "planning" therefore finds "planet" too, and the unfinished "plannin" finds neither. To compare words as your team types them, set the language to `simple`, here and in the index below.

Next, create one index over all the text columns you search.:rust[ Leave out any that use `without_search_folding`:]:go[ Leave out any that use `WithoutSearchFolding`:]:php[ Leave out any that use `withoutSearchFolding`. On PostgreSQL, none of them may be `null`:]

::include[../../rust/examples/shop/docs/tables/src/search/mod.rs#tables/search/11]{meta='title="database/migrations/2026_12_10_000002_index_products_full_text.rs"'}

::include[../../go/examples/shop/docs/tables/search/migrations/index_products_full_text.go#tables/search/11]{meta='title="database/migrations/index_products_full_text.go"'}

::include[../../php/examples/shop/docs/database/samples/2026_12_24_000004_index_products_full_text.php#tables/search/11]{meta='title="database/migrations/2026_12_24_000004_index_products_full_text.php"'}

On PostgreSQL, the index and the table must use the same language. If they differ, the database can't use the index.:rust[ On SQLite, the search reads an FTS5 table named after yours with `_fts` at the end.]:go[ On SQLite, the search reads an FTS5 table named after yours with `_fts` at the end.]:php[ On SQLite, this mode works like the default one.]

A few searches still look for part of a value, without the index:

- A related record's column always does, and so does a column outside the index.
- MySQL and MariaDB do for short words. They skip common words, such as "the", when you search for others too.
- The whole table does when a policy hides one of the indexed columns from the user.

Full-text search needs numbered or simple pages. The panel won't start if you combine it with [cursor pagination or infinite scroll](sorting-and-pagination.md#skipping-the-count).

### Storing the search vector

To rank the matches, PostgreSQL reads the text of each one again. If the text is long:php[ or may be `null`], you may store the result in a column of its own using :rust[`search_vector`]:go[`SearchVector`]:php[`searchVector`]:

::include[../../rust/examples/shop/docs/tables/src/search/mod.rs#tables/search/stored-vector]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/search/admin/products.go#tables/search/stored-vector]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/searching.php#tables/search/stored-vector]{meta='title="app/Admin/ProductResource.php"'}

:rust[The column must be named `search_vector`. Create it]:go[The column must be named `search_vector`. Create it]:php[Create the column] in a migration with its own index:

::include[../../rust/examples/shop/docs/tables/src/search/mod.rs#tables/search/stored-vector-migration]{meta='title="database/migrations/2026_12_10_000003_store_products_search_vector.rs"'}

::include[../../go/examples/shop/docs/tables/search/migrations/store_products_search_vector.go#tables/search/stored-vector-migration]{meta='title="database/migrations/store_products_search_vector.go"'}

::include[../../php/examples/shop/docs/database/samples/2026_12_24_000005_store_products_search_vector.php#tables/search/stored-vector-migration]{meta='title="database/migrations/2026_12_24_000005_store_products_search_vector.php"'}

This method only works with full-text search, and other databases ignore it.

### Using a search engine [#engine]

If Laravel already indexes your model in a search engine, your table may use the same index.

:::rust
Turn on Halogen's `search` feature. Then pass your model's search function to the table, as in `search_engine(Product::search)`. This also chooses `SearchMode::Engine` for you.
:::

:::go
Add your model to `Searchable` in your `laravel.Options`. Then choose `schema.SearchModeEngine` with the `SearchMode` method.
:::

:::php
Pass a function to `searchEngine`. It receives the search and a limit, and returns the primary keys of the matches. With [Laravel Scout](https://laravel.com/docs/scout), you may pass `fn (string $search, int $limit) => Product::search($search)->take($limit)->keys()`. This also chooses `SearchMode::Engine` for you.

Pass the columns that your index holds to `searchable`, so Halogen can check that the user may see them.
:::

The table reads the first 1,000 matches from the engine. If there are more, a message asks the user to refine the search. If a policy hides an indexed column from the user, the table searches the database instead.

## Writing your own search

If you need full control, use :rust[`search_with`]:go[`SearchFunc`]:php[`searchUsing`]. It gives you the query, the user and the text they typed. In this example, an order number must match exactly, while a note may match in part:

::include[../../rust/examples/shop/docs/tables/src/search/mod.rs#tables/search/13]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/admin/number_or_notes.go#tables/search/13]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/searching.php#tables/search/13]{meta='title="app/Admin/OrderResource.php"'}

Your function replaces the search over columns, so say in the placeholder what the box finds. :rust[Always narrow the query you receive and return it, so the resource's scope still applies. To accept either of two conditions, group them with `any`, as above.]:go[Always narrow the query you receive and return it, so the resource's scope still applies. To accept either of two conditions, use a method such as `OrWhereLike`, as above.]:php[To accept either of two conditions, use a method such as `orWhereLike`, as above. The resource's scope still applies.]

If the panel has guests, their searches find nothing, since the function needs a user.

:::php
Pass the columns that your function reads to `searchable`. If a policy hides one of them from the user, the table searches the others in the default way instead.
:::

Your own search only works with the default search mode.

## Testing the search

You may check that a search finds one order and leaves out another:

::include[../../rust/examples/shop/docs/tables/tests/samples/search.rs#tables/search/14]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/tables/search/tests/orders_test.go#tables/search/14]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/OrderSearchTest.php#tables/search/14]{meta='title="tests/Feature/OrderSearchTest.php"'}

## Available methods

These methods go on the table:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Extra fields | `searchable` | `Searchable`, `NewRelatedSearch` | `searchable` | Search fields without a column, or a related record's fields. |
| Whole phrase | `without_split_search_terms` | `WithoutSplitSearchTerms` | `withoutSplitSearchTerms` | Look for the typed text as one phrase. |
| Placeholder | `search_placeholder` | `SearchPlaceholder` | `searchPlaceholder` | Change the text inside the search box. |
| Timing | `search_debounce`, `search_on_blur` | `SearchDebounce`, `SearchOnBlur` | `searchDebounce`, `searchOnBlur` | Change the delay, or wait for `Enter` or for the user to leave the box. |
| Mode | `search_mode` | `SearchMode` | `searchMode` | Choose how the database finds matches. |
| Full text | `search_language`, `search_vector` | `SearchLanguage`, `SearchVector` | `searchLanguage`, `searchVector` | Set the PostgreSQL language or read a stored search vector. |
| Engine | `search_engine` | `SearchMode` | `searchEngine` | Search through Laravel's search engine. |
| Your own search | `search_with` | `SearchFunc` | `searchUsing` | Write the query yourself. |

These methods go on a column:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Search | `searchable` | `Searchable` | `searchable` | Include the column in the table's search box. |
| Own box | `searchable_individually` | `SearchableIndividually` | `searchableIndividually` | Give the column a search box of its own. |
| Main box | `without_global_search` | `WithoutGlobalSearch` | `withoutListSearch` | Keep the column out of the main search box. |
| Exact text | `without_search_folding` | `WithoutSearchFolding` | `withoutSearchFolding` | Tell capital letters and accents apart. |
