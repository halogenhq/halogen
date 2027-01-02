# Searching

Choose what the search box looks through and keep it fast on large tables.

## Introduction

To add a search box to your [table](index.md), call `Searchable` on the columns you want to search. Here, your team can find an order by its number or its customer's name:

```go title="admin/orders.go" preview="A Search by Number or Customer box above orders 10263, 10264 and 10265 with their customers and totals."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders finds an order by its number or its customer's name.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required())
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number).Searchable(),
				table.NewTextColumn(&o.Customer.Name).Label("Customer").Searchable(),
				table.NewTextColumn(&o.Total).Money("USD"),
			)
		})
}

```

The search looks for text anywhere in a value, so "264" finds order 10264. It ignores capital letters and, on most databases, [accents](#accents-and-capital-letters).

Your team may press `/` to go to the search box and `Esc` to empty it.

You may also search numbers and dates. Halogen looks for the typed text inside those values too.

## Searching several words

By default, Halogen looks for each word on its own, and every word must match somewhere. For example, "carter 10263" finds order 10263 when its customer is Ethan Carter. To keep some words together, your team may put them in double quotes.

To always look for the whole phrase, use `WithoutSplitSearchTerms`:

```go title="admin/orders.go"

// NotesTable finds the orders whose notes hold the whole phrase.
func NotesTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Notes).Searchable(),
	).WithoutSplitSearchTerms()
}

```

Halogen reads the first 1,000 characters of a search. If it holds more than 50 words, Halogen looks for the whole phrase.

## Searching fields without a column

You may search a field that your table doesn't show. Pass the fields to `Searchable` on the table itself:

```go title="admin/orders.go"

// FindByCountry also searches the ID and the country, which no column shows.
func FindByCountry(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
	).Searchable(&o.ID, &o.ShippingCountry)
}

```

The table still searches its own searchable columns.

### Searching a related record's column

You may also search a field of a related record by pointing at it through the relationship. In this example, your team can find an order by its customer's email address:

```go title="admin/orders.go"

// FindByEmail finds an order by its customer's email, which no column shows.
func FindByEmail(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
	).Searchable(&o.ID, &o.Customer.Email)
}

```

The relationship can't be a morph-to, since its records come from several tables.

If the table shows the related field, make its [relationship column](relationship-columns.md) searchable instead.

## Giving a column its own search box

If one search box finds too much, you may give a column its own using `SearchableIndividually`:

```go title="admin/customers.go" preview="A Search by Phone box above two more, Search by Email and Search by Phone, over two customers’ emails and phones."

// ContactsTable searches the emails and the phones in boxes of their own.
func ContactsTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Email).SearchableIndividually().WithoutGlobalSearch(),
		table.NewTextColumn(&c.Phone).SearchableIndividually(),
	)
}

```

By default, the main search box still searches the column. To keep a column out of the main box, add `WithoutGlobalSearch`, as the email column does.

## Customizing the search box

If the box searches one or two columns, its placeholder names them. You may write your own using `SearchPlaceholder`:

```go title="admin/orders.go" preview="A Search by order number or note box above orders 10263, 10264 and 10265 with their notes."

// WordedTable says what the search looks in.
func WordedTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
		table.NewTextColumn(&o.Notes).Searchable(),
	).SearchPlaceholder("Search by order number or note")
}

```

### Choosing when the search runs

By default, the table searches 500 milliseconds after the last key. You may change this delay using `SearchDebounce`:

```go title="admin/orders.go"

// QuickTable searches sooner after the last key.
func QuickTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
	).SearchDebounce(250 * time.Millisecond)
}

```

If a search takes a while, you may wait until the user has finished typing. With `SearchOnBlur`, the table searches when the user presses `Enter` or leaves the box:

```go title="admin/orders.go"

// PatientTable searches once the user leaves the box or presses Enter.
func PatientTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
	).SearchOnBlur()
}

```

## Accents and capital letters

Your team doesn't need to type accents, so "pho" finds "Phở". How this works depends on your database:

- MySQL and MariaDB do this on their own. They compare one letter with one letter, so "strasse" doesn't find "Straße".
- PostgreSQL needs its `unaccent` extension.
- SQLite ignores the case of the letters A to Z only, and tells accents apart.

You may enable the PostgreSQL extension in a migration:

```go title="database/migrations/create_unaccent_extension.go"
import (
	"context"

	"go.laravel.com/db"
)

// PostgreSQL uses unaccent to fold accents in substring searches.
func createUnaccentExtension(ctx context.Context) error {
	if db.From(ctx).Dialect() != db.Postgres {
		return nil
	}
	_, err := db.Exec(ctx, "CREATE EXTENSION IF NOT EXISTS unaccent")

	return err
}

```

If capital letters and accents matter in a column, such as one that holds codes, use `WithoutSearchFolding`:

```go title="admin/products.go"

// CodesTable finds a product by its SKU as it is spelled.
func CodesTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.SKU).Searchable().WithoutSearchFolding(),
	)
}

```

## Searching large tables

By default, the database reads every row to answer a search. If your searches become slow, you may choose a search mode that uses an index:

| To search for | Use |
|---|---|
| Part of a name, an email address or a code | [Trigram](#trigram), on PostgreSQL |
| Words in longer text | [Full text](#fulltext) |
| Anything, when you already run a search engine | [Your engine](#engine) |

Pass the mode to `SearchMode`. The default is `schema.SearchModeContains`.

### Trigram search

A trigram index helps PostgreSQL find part of a value without reading the whole table. The results are the same as in the default mode:

```go title="admin/customers.go"

// EmailsTable finds any part of an email through a trigram index.
func EmailsTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Email).Searchable(),
	).SearchMode(schema.SearchModeTrigram)
}

```

Then, create the index in a migration. The `immutable_unaccent` function lets the index ignore accents, as the search does:

```go title="database/migrations/index_customers_email_trigram.go"
import (
	"context"

	"go.laravel.com/db"
)

func indexCustomersEmailTrigram(ctx context.Context) error {
	if db.From(ctx).Dialect() != db.Postgres {
		return nil
	}
	for _, statement := range []string{
		"CREATE EXTENSION IF NOT EXISTS pg_trgm",
		`CREATE OR REPLACE FUNCTION immutable_unaccent(text) RETURNS text
			LANGUAGE sql IMMUTABLE PARALLEL SAFE STRICT
			AS $$ SELECT public.unaccent('public.unaccent'::regdictionary, $1) $$`,
		`CREATE INDEX customers_email_trigram ON customers
			USING gin (immutable_unaccent(email) gin_trgm_ops)`,
		"ANALYZE customers",
	} {
		if _, err := db.Exec(ctx, statement); err != nil {
			return err
		}
	}

	return nil
}

```

Create an index like this for each column you search. `ANALYZE` tells PostgreSQL what the index holds, and until it runs, the database may not use the index. On other databases, this mode works like the default one.

The command palette and a [relationship select](../forms/relationship-select.md) use the same indexes when they search these columns.

### Full-text search

Full-text search looks for words and puts the best matches first, until the user sorts the table. It finds a word by its start, so "head" finds "headphones" and "phones" doesn't. A quoted phrase, such as "head phones", matches whole words. On PostgreSQL the search also knows the language, so "running" finds "run". You may set the language using `SearchLanguage`:

```go title="admin/products.go"

// ProductsTable lists the products that the words describe best first.
func ProductsTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Searchable(&p.Name, &p.Description).
		SearchMode(schema.SearchModeFullText).
		SearchLanguage("english")
}

```

The default language is `english`, and only PostgreSQL uses it. It compares the roots of words, and "plan" is the root of "planning". A search for "planning" therefore finds "planet" too, and the unfinished "plannin" finds neither. To compare words as your team types them, set the language to `simple`, here and in the index below.

Next, create one index over all the text columns you search. Leave out any that use `WithoutSearchFolding`:

```go title="database/migrations/index_products_full_text.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/schema"
)

func indexProductsFullText(ctx context.Context) error {
	switch db.From(ctx).Dialect() {
	case db.Postgres:
		return schema.Alter(ctx, "products", func(table *schema.Blueprint) {
			table.FullText("name", "description").Language("english")
		})
	case db.MySQL, db.MariaDB:
		return schema.Alter(ctx, "products", func(table *schema.Blueprint) {
			table.FullText("name", "description")
		})
	}
	for _, statement := range []string{
		`CREATE VIRTUAL TABLE products_fts USING fts5(name, description,
			content = 'products', content_rowid = 'id',
			tokenize = 'unicode61 remove_diacritics 2')`,
		`CREATE TRIGGER products_fts_insert AFTER INSERT ON products BEGIN
			INSERT INTO products_fts (rowid, name, description)
			VALUES (new.id, new.name, new.description); END`,
		`CREATE TRIGGER products_fts_delete AFTER DELETE ON products BEGIN
			INSERT INTO products_fts (products_fts, rowid, name, description)
			VALUES ('delete', old.id, old.name, old.description); END`,
		`CREATE TRIGGER products_fts_update AFTER UPDATE ON products BEGIN
			INSERT INTO products_fts (products_fts, rowid, name, description)
			VALUES ('delete', old.id, old.name, old.description);
			INSERT INTO products_fts (rowid, name, description)
			VALUES (new.id, new.name, new.description); END`,
		"INSERT INTO products_fts (products_fts) VALUES ('rebuild')",
	} {
		if _, err := db.Exec(ctx, statement); err != nil {
			return err
		}
	}

	return nil
}

```

On PostgreSQL, the index and the table must use the same language. If they differ, the database can't use the index. On SQLite, the search reads an FTS5 table named after yours with `_fts` at the end.

A few searches still look for part of a value, without the index:

- A related record's column always does, and so does a column outside the index.
- MySQL and MariaDB do for short words. They skip common words, such as "the", when you search for others too.
- The whole table does when a policy hides one of the indexed columns from the user.

Full-text search needs numbered or simple pages. The panel won't start if you combine it with [cursor pagination or infinite scroll](sorting-and-pagination.md#skipping-the-count).

### Storing the search vector

To rank the matches, PostgreSQL reads the text of each one again. If the text is long, you may store the result in a column of its own using `SearchVector`:

```go title="admin/products.go"

// StoredProductsTable ranks the products by their stored words.
func StoredProductsTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Searchable(&p.Name, &p.Description).
		SearchMode(schema.SearchModeFullText).
		SearchLanguage("english").
		SearchVector()
}

```

The column must be named `search_vector`. Create it in a migration with its own index:

```go title="database/migrations/store_products_search_vector.go"
import (
	"context"

	"go.laravel.com/db"
)

func storeProductsSearchVector(ctx context.Context) error {
	if db.From(ctx).Dialect() != db.Postgres {
		return nil
	}
	for _, statement := range []string{
		`ALTER TABLE products ADD COLUMN search_vector tsvector GENERATED ALWAYS AS (
			to_tsvector('english', coalesce(name, ''))
			|| to_tsvector('english', coalesce(description, ''))) STORED`,
		"CREATE INDEX products_search_vector ON products USING gin (search_vector)",
	} {
		if _, err := db.Exec(ctx, statement); err != nil {
			return err
		}
	}

	return nil
}

```

This method only works with full-text search, and other databases ignore it.

### Using a search engine

If Laravel already indexes your model in a search engine, your table may use the same index.

Add your model to `Searchable` in your `laravel.Options`. Then choose `schema.SearchModeEngine` with the `SearchMode` method.

The table reads the first 1,000 matches from the engine. If there are more, a message asks the user to refine the search. If a policy hides an indexed column from the user, the table searches the database instead.

## Writing your own search

If you need full control, use `SearchFunc`. It gives you the query, the user and the text they typed. In this example, an order number must match exactly, while a note may match in part:

```go title="admin/orders.go"

// NumberOrNotes finds an order by its whole number or any part of its notes.
func NumberOrNotes(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number)).
		SearchPlaceholder("Search by order number or note").
		SearchFunc(numberOrNotes)
}

func numberOrNotes(_ context.Context, query *model.Builder[models.Order], _ *models.User, search string) (*model.Builder[models.Order], error) {
	return query.WhereEq("number", search).OrWhereLike("notes", "%"+search+"%", false), nil
}

```

Your function replaces the search over columns, so say in the placeholder what the box finds. Always narrow the query you receive and return it, so the resource's scope still applies. To accept either of two conditions, use a method such as `OrWhereLike`, as above.

If the panel has guests, their searches find nothing, since the function needs a user.

Your own search only works with the default search mode.

## Testing the search

You may check that a search finds one order and leaves out another:

```go title="tests/orders_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestStaffFindAnOrderByItsNumber(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	wanted := client.Create(factories.Order, func(o *models.Order) { o.Number = "40263" })
	other := client.Create(factories.Order, func(o *models.Order) { o.Number = "40481" })

	page := client.ActingAs(&staff).Get("/admin/orders?search=40263").AssertOK()

	halogentest.ReadList(t, page).
		AssertCanSeeTableRecords(wanted.Number).
		AssertCanNotSeeTableRecords(other.Number)
}

```

## Available methods

These methods go on the table:

| Option | Method | Does |
|---|---|---|
| Extra fields | `Searchable`, `NewRelatedSearch` | Search fields without a column, or a related record's fields. |
| Whole phrase | `WithoutSplitSearchTerms` | Look for the typed text as one phrase. |
| Placeholder | `SearchPlaceholder` | Change the text inside the search box. |
| Timing | `SearchDebounce`, `SearchOnBlur` | Change the delay, or wait for `Enter` or for the user to leave the box. |
| Mode | `SearchMode` | Choose how the database finds matches. |
| Full text | `SearchLanguage`, `SearchVector` | Set the PostgreSQL language or read a stored search vector. |
| Engine | `SearchMode` | Search through Laravel's search engine. |
| Your own search | `SearchFunc` | Write the query yourself. |

These methods go on a column:

| Option | Method | Does |
|---|---|---|
| Search | `Searchable` | Include the column in the table's search box. |
| Own box | `SearchableIndividually` | Give the column a search box of its own. |
| Main box | `WithoutGlobalSearch` | Keep the column out of the main search box. |
| Exact text | `WithoutSearchFolding` | Tell capital letters and accents apart. |
