# Custom Data Sources

Build a resource over files, an API or any other data that isn't a model in your application.

## Introduction

A resource usually reads a model from your database. But some records are elsewhere, such as product photos on a disk or customers in another system. You may write a record store for them, which tells Halogen how to list, find and change the records.

The resource then works like any other, with a list, pages, actions and a policy. If you only need a read-only table on a page, use a [table with custom data](../tables/custom-data.md).

This page builds a **Photos** list over the files that the product form uploads.

## Writing a record store

A store has a row type and a few functions.

This one lists the photos in the `products/` folder, finds one by its name and deletes it:

```go title="stores/product_photos.go"
import (
	"cmp"
	"context"
	"net/http"
	"path"
	"slices"
	"strings"

	"go.laravel.com/storage"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"

	"shop/models"
)

// ProductPhoto is a product photo, named by its file name in the public
// disk's products/ folder.
type ProductPhoto struct {
	Name string `json:"name"`
	// Size is the file's size, in bytes.
	Size int64 `json:"size"`
}

// ProductPhotos is the photos that the product form uploads to the public
// disk's products/ folder.
type ProductPhotos struct{}

// photo returns the photo named name, or nil when no file of the folder has
// that name.
func photo(ctx context.Context, disk *storage.Disk, name string) (*ProductPhoto, error) {
	if name == "" || strings.HasPrefix(name, ".") || strings.ContainsAny(name, `/\`) {
		return nil, nil
	}
	file := "products/" + name
	missing, err := disk.Missing(ctx, file)
	if err != nil || missing {
		return nil, err
	}
	size, err := disk.Size(ctx, file)
	if err != nil {
		return nil, err
	}

	return &ProductPhoto{Name: name, Size: size}, nil
}

// Capabilities says that the photos search their names, and sort by name
// and size.
func (ProductPhotos) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"name", "size"}, Searchable: true}
}

// Records lists the folder's photos that the search finds, in the requested
// order, and then by name.
func (ProductPhotos) Records(ctx context.Context, q halogen.SourceQuery, _ *models.User) (halogen.SourcePage[ProductPhoto], error) {
	disk := storage.Use("public")
	search := strings.ToLower(q.Search)
	var photos []ProductPhoto
	for file, err := range disk.Files(ctx, "products") {
		if err != nil {
			return halogen.SourcePage[ProductPhoto]{}, err
		}
		name := path.Base(file)
		if !strings.Contains(strings.ToLower(name), search) {
			continue
		}
		found, err := photo(ctx, disk, name)
		if err != nil {
			return halogen.SourcePage[ProductPhoto]{}, err
		}
		if found != nil {
			photos = append(photos, *found)
		}
	}
	slices.SortFunc(photos, func(a, b ProductPhoto) int {
		for _, level := range q.Sort {
			order := cmp.Compare(a.Name, b.Name)
			if level.Name == "size" {
				order = cmp.Compare(a.Size, b.Size)
			}
			if level.Descending {
				order = -order
			}
			if order != 0 {
				return order
			}
		}
		return cmp.Compare(a.Name, b.Name)
	})
	total := len(photos)
	start := min(q.Offset(), total)

	return halogen.SourcePage[ProductPhoto]{Rows: photos[start:min(start+q.PerPage, total)], Total: &total}, nil
}

// Find returns the photo named key, or nil when key names none.
func (ProductPhotos) Find(ctx context.Context, key string, _ *models.User) (*ProductPhoto, error) {
	return photo(ctx, storage.Use("public"), key)
}

// Delete deletes the photo named key.
func (ProductPhotos) Delete(ctx context.Context, key string, _ *models.User) error {
	disk := storage.Use("public")
	found, err := photo(ctx, disk, key)
	if err != nil {
		return err
	}
	if found == nil {
		return web.Errorf(http.StatusNotFound, "Not Found")
	}

	return disk.Delete(ctx, "products/"+key)
}

```

### Choosing the key

Each record needs a key that never changes and that no other record has. Addresses and actions use it to name the record. The photos use their file name.

You name the key later, when you create the resource.

:::warning
The key comes from the address, so check it before you use it. This store refuses a name with a slash. Otherwise, a request could read or delete a file outside the folder.
:::

### Listing the records

`Records` returns one page of rows. The query has the search text, the sort, the filters and the page that the user asked for. Your store has to apply them, in this order:

1. Keep the rows that match the search and the filters.
2. Sort them. End with the key, so rows with equal values stay in the same order on every page.
3. Take the page, starting at `q.Offset()`.

A date filter asks for a range, such as the last seven days. Use `table.Period(ctx, q.Filters["taken_at"])` to get its first and last moment in the panel's time zone. An end that the user left open is `nil`.

Then tell Halogen what the store can do by returning it from `Capabilities`. List the columns it can sort in `Sortable` and those it can filter in `Filterable`. Set `Searchable` to `true` if it can search. If the table asks for more, the panel doesn't start.

Return the total number of matches if you know it. Without a total, your team sees Previous and Next instead of page numbers.

In that case, return up to `q.Limit()` rows. The extra row tells Halogen that there's another page.

### Finding a record

`Find` returns one record by its key. The View page, the Edit page and the actions on a row all need it. If there's no such record, or the user may not see it, return `nil`. The response is then `404`.

### Deleting a record

`Delete` removes the record with this key. Without it, there are no **Delete** buttons.

:::warning
Halogen can't add a scope to your store. If a user or a [tenant](../users/tenancy.md) may only see some records, check that in every function that reads or writes.
:::

## Adding the resource

Pass the store and its key to `NewStoreResource`, and register the result on the panel:

```go title="admin/photos.go" preview="The Photos list with file names and sizes in bytes, the largest first."

// Photos lists the photos that the product form uploads, which arrive and
// change through that form, largest first.
func Photos() *halogen.StoreResource[stores.ProductPhoto, models.User] {
	return halogen.NewStoreResource(stores.ProductPhotos{}, func(p *stores.ProductPhoto) *string { return &p.Name }).
		Slug("photos").
		ModelLabel("photo").
		PluralModelLabel("photos").
		NavigationLabel("Photos").
		NavigationIcon(schema.IconImages).
		NavigationGroup("Catalog").
		NavigationSort(3).
		RecordTitleAttribute(func(p *stores.ProductPhoto) *string { return &p.Name }).
		WithoutCreatePage().
		WithoutEditPage().
		WithoutViewPage().
		Policy(halogen.Policy[stores.ProductPhoto, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Delete:  DeletePhoto,
		}).
		Table(func(p *stores.ProductPhoto) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Label("File name").Sortable().Searchable(),
				table.NewTextColumn(&p.Size).Numeric(0).Suffix(" bytes").Sortable(),
			).
				DefaultSort(&p.Size, table.SortDirectionDesc).
				Paginated(25, 50)
		})
}

// DeletePhoto lets an admin delete a photo that no product shows.
func DeletePhoto(photo *stores.ProductPhoto) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role != models.RoleAdmin {
			return auth.Deny("Only an admin deletes a photo.")
		}
		shown, err := model.Query[models.Product]().
			WhereJSONContains("images", "products/"+photo.Name).
			Exists(ctx)
		if err != nil {
			return err
		}
		if shown {
			return auth.Deny("A product shows this photo: remove it from the product first.")
		}

		return nil
	}
}

```

Your team adds photos on the product form, so this resource only needs a list. Use `WithoutCreatePage`, `WithoutEditPage` and `WithoutViewPage` to leave them out.

By default, each row has a menu with **Edit** and **Delete**, and selected rows have **Delete**. Halogen leaves out what your store or your pages don't support, so this menu only has **Delete**.

If you keep a page, the store must support it. Create and Edit need a form too. Halogen checks this when the panel starts.

The [navigation](index.md), [lifecycle hooks](lifecycle-hooks.md), [table widgets](../widgets/dashboards.md#table-widgets) and notifications work as they do for a model. Only a widget's `Scope` doesn't, because it changes a model's query. You may also open the resource to [AI clients](../ai-and-api/resource-access.md) and to the [HTTP API](../ai-and-api/http-api.md). They read and write through your store too.

## Creating and updating records

If the data can change, the store may write it too. This store keeps the notices of a website in a table that belongs to another application:

```go title="stores/notices.go"

// Find returns the notice whose key is key, or nil when there is none.
func (Notices) Find(ctx context.Context, key string, _ *models.User) (*Notice, error) {
	found, err := db.Table("storefront_notices").WhereEq("key", key).Limit(1).Get[Notice](ctx)
	if err != nil || len(found) == 0 {
		return nil, err
	}

	return &found[0], nil
}

// Create adds a notice at its first revision.
func (Notices) Create(ctx context.Context, data *form.FormData[Notice], _ *models.User) (*Notice, error) {
	created := Notice{Key: str.ULID(), Body: data.Record().Body, Revision: 1}
	err := db.Table("storefront_notices").Insert(ctx, db.Values{
		"key": created.Key, "body": created.Body, "revision": created.Revision,
	})

	return &created, err
}

// Version returns the notice's revision, which the edit page sends back.
func (Notices) Version(notice *Notice) string {
	return strconv.FormatInt(notice.Revision, 10)
}

// Update writes the notice unless someone saved it since version.
func (n Notices) Update(ctx context.Context, key, version string, data *form.FormData[Notice], user *models.User) (halogen.Stored[Notice], error) {
	// Revisions start at 1, so a version that isn't one matches none.
	revision, _ := strconv.ParseInt(version, 10, 64)
	written, err := db.Table("storefront_notices").
		WhereEq("key", key).
		WhereEq("revision", revision).
		Update(ctx, db.Values{"body": data.Record().Body, "revision": revision + 1})
	if err != nil {
		return halogen.Stored[Notice]{}, err
	}
	current, err := n.Find(ctx, key, user)
	if err != nil {
		return halogen.Stored[Notice]{}, err
	}
	if current == nil {
		return halogen.Stored[Notice]{}, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return halogen.Stored[Notice]{Record: current, Stale: written == 0}, nil
}

// Exists reports whether the store holds a notice whose key is key.
func (Notices) Exists(ctx context.Context, key string) (bool, error) {
	return db.Table("storefront_notices").WhereEq("key", key).Exists(ctx)
}

```

Halogen sees which functions the store has, so you don't list them.

The functions that create and update receive data that the form has validated. They return the record as it is after the write.

### Refusing a stale save

Two people may edit the same notice at once. Without a check, the second save would replace the first one, and nobody would notice.

If your records have a revision or a modification time, return it from `Version`. The Edit page sends it back with the save. Compare it in the same step as the write, as the example does with a condition on the update.

If it doesn't match, or it isn't a version that your store could have given, write nothing and return the current record with `Stale` set to `true`. Your team then sees [what changed](editing-records.md#stale-saves).

If the store has no version, Halogen compares the form's values before it calls your function. That catches most cases, but not a change made during the call. To turn the check off, use `WithoutVersionCheck`. The last save then wins.

### Handling a failed write

A store writes outside the panel's database transaction. This changes two things:

- An error in a hook that runs after the write doesn't undo it. Check what you need in a hook that runs before it.
- A bulk action writes each record on its own. If one fails, the others stay written.

For the same reason, an action on a store can't be `Atomic`. An `Undoable` action needs a store that can update, so that Halogen can put the values back.

### Telling a deleted record from a private one

If the panel has an [activity log](activity-log.md), add `Exists`. It says whether the key exists, whoever may see it. The log can then show the entries of a deleted record. Without it, the log leaves out every entry whose record the reader can't find.

## Testing the store

Halogen has a test that checks a store against these rules. Give it a few keys that exist and tell it what a search should find:

```go title="tests/photos_test.go"

func TestThePhotoStoreConforms(t *testing.T) {
	client := tests.New(t, laraveltest.FakeDisk("public"))
	ctx := client.Context()
	public := client.Disk("public")
	for path, contents := range map[string]string{
		"products/aria-front.jpg": "the front",
		"products/aria-side.jpg":  "the right",
		"products/nova-front.jpg": "the speaker",
		"logo.svg":                "the shop's logo",
	} {
		if err := public.Put(ctx, path, []byte(contents)); err != nil {
			t.Fatal(err)
		}
	}
	admin := client.Create(factories.User)

	fixtures := halogentest.NewStoreFixtures(&admin, func(p *stores.ProductPhoto) *string { return &p.Name },
		"aria-front.jpg", "aria-side.jpg", "nova-front.jpg").
		Search("aria", "aria-front.jpg", "aria-side.jpg").
		Sort(func(p *stores.ProductPhoto) *int64 { return &p.Size }).
		Outside("../logo.svg")
	halogentest.AssertStoreConforms(t, ctx, stores.ProductPhotos{}, fixtures)
}

```

It checks that every key can be found and that each page has the right rows in a steady order. You may tell it more about your store:

- `Search` takes a text and the keys it should find.
- `Sort` takes a column in which at least two records have the same value.
- `Outside` names a key that the store must refuse.
- `Create` and `Update` take the values to save, if the store writes.

:::warning
If the store can delete, the test deletes a record. It takes the one it wrote, or the first key you gave when it wrote none. Only run it on test data.
:::

## What a custom source can't do

These features read or write a model's table, so a resource over a store doesn't have them:

- a query scope, a tenant's ownership and a version column, which the store handles itself
- [lenses](lenses.md), [soft deletes](deleting-records.md) and reordering
- [relation managers](managing-relationships.md) and [nesting under a parent](nested-resources.md)
- [global search](global-search.md)
- [imports](importing.md) and [exports](exporting.md)
- tabs, groups and cursor pagination in the table
- a plugin's field that keeps its value outside the record

The form can't edit a related record or repeat related records. A repeater over a list in the record itself works.

A row type with a `form.Secret` field isn't allowed either, because the store would send the secret to the browser.

## Available methods

These functions make up a record store and connect it to a resource.

| Option | Method | Does |
|---|---|---|
| List | `Records` | Return one page of rows. |
| List options | `Capabilities` | Say what the list can sort, search and filter. |
| Date filter | `table.Period` | Read the range that a date filter asks for. |
| Key | `NewStoreResource` | Name the field that identifies a record. |
| Find | `StoreFinder.Find` | Return a record by its key. |
| Create | `StoreCreator.Create` | Add a record. |
| Update | `StoreUpdater.Update`, `Stored` | Write a record or report a stale save. |
| Delete | `StoreDeleter.Delete` | Remove a record. |
| Version | `StoreVersioner.Version` | Return a record's revision. |
| Existence | `StoreExister.Exists` | Say whether a key exists for anyone. |
| Supported writes | Read from the store's functions | Say which functions the store has. |
| Resource | `NewStoreResource` | Build a resource over the store. |
| Pages | `WithoutCreatePage`, `WithoutEditPage`, `WithoutViewPage` | Leave out a page. |
| Stale saves | `WithoutVersionCheck` | Save without comparing versions. |
| Clients | `AI`, `API` | Open the resource to AI clients and scripts. |
| Test | `AssertStoreConforms`, `NewStoreFixtures` | Check the store against these rules. |
