package events

import (
	"net/url"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// No model of The Forge finds its records by an outside system's ID, so these tests' does by its price.

func TestAnImportFindsItsRecordByAnIntegerPastADoublesDigits(t *testing.T) {
	const kept, renamed = int64(9007199254740992), int64(9007199254740993)
	client := booking(t, func(m *models.Meetup) *imports.Importer {
		return imports.New(imports.NewColumn(&m.Title).RequiredMapping(), imports.NewColumn(&m.Price).RequiredMapping()).ResolveRecord(&m.Price)
	})
	ctx := client.Context()
	for title, price := range map[string]int64{"Kept": kept, "Renamed": renamed} {
		if err := model.Create(ctx, &models.Meetup{Title: title, Price: new(price), StartsAt: time.Now()}); err != nil {
			t.Fatal(err)
		}
	}

	book(t, client, "title,price\r\nRust Hanoi,9007199254740993\r\n")

	for price, title := range map[int64]string{kept: "Kept", renamed: "Rust Hanoi"} {
		found, err := model.Query[models.Meetup]().WhereEq("price", price).Get(ctx)
		if err != nil {
			t.Fatal(err)
		}
		if len(found) != 1 || found[0].Title != title {
			t.Errorf("%d is the price of %d meetups, the first of them %v, not %s alone", price, len(found), found, title)
		}
	}
}

// Spreadsheets write "-" for none, and the field strips it.
func TestAnImportsRowWhoseKeyIsCleanedAwayFindsNoRecord(t *testing.T) {
	for name, importer := range map[string]func(m *models.Meetup) *imports.Importer{
		"nil": func(m *models.Meetup) *imports.Importer {
			return imports.New(imports.NewColumn(&m.Price), imports.NewColumn(&m.StreamURL)).ResolveRecord(&m.StreamURL)
		},
		"nil, only updating": func(m *models.Meetup) *imports.Importer {
			return imports.New(imports.NewColumn(&m.Price), imports.NewColumn(&m.StreamURL)).ResolveRecord(&m.StreamURL).UpdateOnly()
		},
		"empty": func(m *models.Meetup) *imports.Importer {
			return imports.New(imports.NewColumn(&m.Price), imports.NewColumn(&m.Title)).ResolveRecord(&m.Title)
		},
	} {
		t.Run(name, func(t *testing.T) {
			client := booking(t, importer)
			ctx := client.Context()
			if err := model.Create(ctx, &models.Meetup{StartsAt: time.Now()}); err != nil {
				t.Fatal(err)
			}
			before, err := model.Query[models.Meetup]().Count(ctx)
			if err != nil {
				t.Fatal(err)
			}

			book(t, client, "price,title,stream_url\r\n73219,-,-\r\n")

			after, err := model.Query[models.Meetup]().Count(ctx)
			if err != nil {
				t.Fatal(err)
			}
			created := 1
			if name == "nil, only updating" {
				created = 0
			}
			priced, err := model.Query[models.Meetup]().WhereEq("price", 73219).Count(ctx)
			if err != nil {
				t.Fatal(err)
			}
			if after-before != created || priced != created {
				t.Errorf("the row created %d meetups and wrote %d, not %d", after-before, priced, created)
			}
		})
	}
}

func booking(t *testing.T, importer func(m *models.Meetup) *imports.Importer) *laraveltest.Client {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()

	return tests.New(t, laraveltest.Env(map[string]string{"QUEUE_CONNECTION": "sync"}), laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, halogen.NewPanel("feed", policies.ViewPanel).
			Renderer(renderer).
			DatabaseNotifications(databasenotifications.New("notifications")).
			Resources(creating("bookings").
				Form(func(m *models.Meetup) *form.Form {
					return form.New(form.NewTextInput(&m.Title).Default("Untitled").StripCharacters("-"), form.NewDateTimePicker(&m.StartsAt).Default(time.Now()), form.NewTextInput(&m.Price), form.NewTextInput(&m.StreamURL).StripCharacters("-"))
				}).
				Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) }).
				Import(importer)))
	}))
}

func book(t *testing.T, client *laraveltest.Client, sheet string) {
	t.Helper()
	halogentest.Import(tests.As(t, client, models.RoleAdmin).WithoutRedirects().From("/feed/bookings"), "/feed/bookings", "bookings.csv", []byte(sheet), nil).
		AssertRedirect("/feed/bookings")
}

func TestANumberRuleComparesAnIntegerColumnExactly(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, halogen.NewPanel("feed", policies.ViewPanel).
			Renderer(renderer).
			// A join has a column of the name.
			Resources(hiding("bookings").
				Scope(func(query *model.Builder[models.Meetup]) *model.Builder[models.Meetup] {
					return query.LeftJoin("meetups as others", "others.id", "=", "meetups.id")
				}).
				Table(func(m *models.Meetup) *table.Table {
					return table.New(table.NewTextColumn(&m.Title)).Filters(table.NewQueryBuilder().Constraints(
						table.NewNumberConstraint(&m.Price).Nullable(), table.NewNumberConstraint(&m.ReservedSeats)))
				})))
	}))
	ctx := client.Context()
	if _, err := model.Query[models.Meetup]().Update(ctx, map[string]any{"price": nil, "reserved_seats": 0}); err != nil {
		t.Fatal(err)
	}
	for title, price := range map[string]*int64{"Free": new(int64(-2)), "Low": new(int64(1)), "Kept": new(int64(9007199254740992)), "Renamed": new(int64(9007199254740993)), "Unpriced": nil} {
		if err := model.Create(ctx, &models.Meetup{Title: title, Price: price, ReservedSeats: 7, StartsAt: time.Now()}); err != nil {
			t.Fatal(err)
		}
	}
	browser := tests.As(t, client, models.RoleAdmin)
	every := browser.Get("/feed/bookings").AssertOK().Prop[int]("records.total")

	for _, rule := range []struct {
		column, operator, value string
		total                   int
	}{
		{"price", "is_min", "1.5", 2},
		{"price", "is_min.inverse", "1.5", 2},
		{"price", "is_max", "1.5", 2},
		{"price", "is_max.inverse", "1.5", 2},
		{"price", "is_max", "-2.5", 0},
		{"price", "is_min", "-2.5", 4},
		{"price", "equals", "1.5", 0},
		{"price", "equals.inverse", "1.5", every},
		{"price", "equals.inverse", "1", every - 1},
		{"price", "equals", "1e0", 1},
		{"price", "equals", "9007199254740993", 1},
		{"price", "is_min", "9007199254740993", 1},
		{"price", "is_max", "9007199254740992.5", 3},
		{"price", "is_min", "1e30", 0},
		{"price", "is_min.inverse", "1e30", 4},
		{"price", "is_max", "1e30", 4},
		{"price", "is_max.inverse", "1e30", 0},
		{"price", "is_max", "-9223372036854775809", 0},
		{"price", "is_filled.inverse", "", every - 4},
		{"reserved_seats", "is_min", "3000000000", 0},
		{"reserved_seats", "is_max", "3000000000", every},
		{"reserved_seats", "equals", "3000000000", 0},
		{"reserved_seats", "equals.inverse", "3000000000", every},
		{"reserved_seats", "equals", "7", 5},
		{"price", "is_min", "many", every},
	} {
		query := url.Values{
			"filter[builder][0][constraint]": {rule.column}, "filter[builder][0][operator]": {rule.operator}, "filter[builder][0][value]": {rule.value},
		}
		if total := browser.Get("/feed/bookings?" + query.Encode()).AssertOK().Prop[int]("records.total"); total != rule.total {
			t.Errorf("%s %s %s keeps %d records, not %d", rule.column, rule.operator, rule.value, total, rule.total)
		}
	}
}
