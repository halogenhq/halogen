package audience

import (
	"fmt"
	"net/url"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestTheReadersListCountsItsFirstTenThousandReaders(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	seeded, err := model.Query[models.Subscriber]().WhereEq("publication_id", forge.ID).Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	now := time.Now()
	rows := make([]db.Values, 0, 500)
	for i := range 10_001 - seeded {
		rows = append(rows, db.Values{
			"publication_id": forge.ID, "email": fmt.Sprintf("bulk%05d@example.org", i), "first_name": "Bulk",
			"interests": "[]", "status": "subscribed", "locale": "en", "source": "import", "created_at": now, "updated_at": now,
		})
		if len(rows) == cap(rows) || i == 10_000-seeded {
			if err := db.Table("subscribers").Insert(ctx, rows...); err != nil {
				t.Fatal(err)
			}
			rows = rows[:0]
		}
	}
	moderator := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "moderator")

	// Past the limit, the list counts no further, and its total reads as
	// 10,000 and more.
	list := halogentest.LoadTable(t, moderator.Get("/admin/forge/subscribers?filter[]=").AssertOK())
	if limit := list.Prop[schema.Resource]("resource").Table.CountLimit; limit == nil || *limit != 10_000 {
		t.Errorf("the table counts up to %v", limit)
	}
	halogentest.AssertCountTableRecords(t, list, 10_001)

	// A search narrows it to an exact count.
	halogentest.AssertCountTableRecords(t, halogentest.LoadTable(t, moderator.Get("/admin/forge/subscribers?filter[]=&search=bulk0000").AssertOK()), 10)
}

func TestAReaderIsLookedUpByTheirAddressOrTheirNameAlone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	reader := func(first, email string) models.Subscriber {
		subscriber := models.Subscriber{PublicationID: forge.ID, FirstName: first, Email: email, Interests: db.JSON[[]string]{V: []string{}}}
		if err := model.Create(ctx, &subscriber); err != nil {
			t.Fatal(err)
		}
		return subscriber
	}
	byAddress := reader("Quang", "xuan.reader@example.org")
	byName := reader("Xuan", "quang.reader@example.org")
	moderator := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "moderator")

	list := halogentest.LoadTable(t, moderator.Get("/admin/forge/subscribers?filter[]=").AssertOK())
	for _, column := range list.Prop[schema.Resource]("resource").Table.Columns {
		name := string(column.Props["name"])
		if individually := string(column.Props["searchableIndividually"]) == "true"; individually != (name == `"email"` || name == `"first_name"`) {
			t.Errorf("the %s column searches on its own: %v", name, individually)
		}
	}

	query := func(key, value string) string {
		return "/admin/forge/subscribers?filter[]=&" + url.Values{key: {value}}.Encode()
	}
	address := halogentest.LoadTable(t, moderator.Get(query("search_columns[email]", "xuan")).AssertOK())
	halogentest.AssertCountTableRecords(t, address, 1)
	halogentest.AssertCanSeeTableRecords(t, address, byAddress.ID)
	name := halogentest.LoadTable(t, moderator.Get(query("search_columns[first_name]", "xuan")).AssertOK())
	halogentest.AssertCountTableRecords(t, name, 1)
	halogentest.AssertCanSeeTableRecords(t, name, byName.ID)
	if q := name.Prop[schema.TableQuery]("query"); q.SearchColumns["first_name"] != "xuan" {
		t.Errorf("the list's query searches %v", q.SearchColumns)
	}
	halogentest.AssertCountTableRecords(t, halogentest.LoadTable(t, moderator.Get(query("search", "xuan")).AssertOK()), 2)
	// A column that doesn't search on its own is no search.
	all, err := model.Query[models.Subscriber]().WhereEq("publication_id", forge.ID).Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	halogentest.AssertCountTableRecords(t, halogentest.LoadTable(t, moderator.Get(query("search_columns[status]", "zzz")).AssertOK()), all)
}
