package posts

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"net/url"
	"strconv"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

func navigationOf(t *testing.T, as *webtest.Client, page, list string) schema.RecordNavigation {
	t.Helper()

	return as.Get(page + "?" + url.Values{"list": {list}}.Encode()).AssertOK().
		ReloadOnly("recordNavigation").AssertOK().Prop[schema.RecordNavigation]("recordNavigation")
}

func listedKeys(t *testing.T, as *webtest.Client, list, query string) []string {
	t.Helper()
	var keys []string
	for page := 1; ; page++ {
		read := as.Get(list + "?" + query + "&per_page=50&page=" + strconv.Itoa(page)).AssertOK()
		for _, record := range read.Prop[[]map[string]any]("records.data") {
			keys = append(keys, fmt.Sprint(record["id"]))
		}
		if float64(page) >= read.Prop[float64]("records.last_page") {
			return keys
		}
	}
}

// Equal values, missing values, a related record's and a relationship's count order records each in a way of their own.
func TestPreviousAndNextLeadThroughEachListInItsOrder(t *testing.T) {
	client := tests.New(t)
	for _, c := range []struct {
		role           models.Role
		resource, lens string
		queries        []string
	}{
		{models.RoleEditor, "posts", "", []string{
			"", "sort=-title", "sort=submitted_at", "sort=-submitted_at", "sort=user__name", "group=-stage", "group=category", "group=-category&sort=-user__name",
			"search=rust", "filter[published]=1&sort=title",
		}},
		{models.RoleAdmin, "staff", "", []string{"", "sort=posts_count", "sort=-posts_count", "search=an"}},
		{models.RoleAdmin, "staff", "top-writers", []string{"", "sort=output"}},
		{models.RoleEditor, "meetups", "", []string{"", "sort=starts_at", "sort=-starts_at"}},
	} {
		as := tests.As(t, client, c.role)
		resource := "/admin/forge/" + c.resource
		for _, query := range c.queries {
			list, carried := resource, query
			if c.lens != "" {
				list, carried = resource+"/lenses/"+c.lens, strings.TrimSuffix("lens="+c.lens+"&"+query, "&")
			}
			t.Run(list+"?"+query, func(t *testing.T) {
				keys := listedKeys(t, as, list, query)
				if len(keys) < 2 {
					t.Fatalf("the list holds %v", keys)
				}
				for i, key := range keys {
					want := schema.RecordNavigation{Position: new(int64(i + 1)), Total: new(int64(len(keys)))}
					if i > 0 {
						want.Previous = &keys[i-1]
					}
					if i+1 < len(keys) {
						want.Next = &keys[i+1]
					}
					if got := navigationOf(t, as, resource+"/"+key+"/edit", carried); !same(got, want) {
						t.Errorf("record %s: %s, not %s", key, encoded(got), encoded(want))
					}
				}
			})
		}
	}
}

func same(a, b schema.RecordNavigation) bool {
	return encoded(a) == encoded(b)
}

func encoded(n schema.RecordNavigation) string {
	encoded, _ := json.Marshal(n)

	return string(encoded)
}

func TestAReadOfTheNeighboursIsBoundedWhateverTheListHolds(t *testing.T) {
	log, listen := listening()
	client := tests.New(t, listen)
	page := tests.As(t, client, models.RoleModerator).Get("/admin/forge/comments/60/edit?list=").AssertOK()
	log.take()

	page.ReloadOnly("recordNavigation").AssertOK().AssertPropCount("recordNavigation", 4)
	queries := log.take()
	if len(queries) > 9 {
		t.Errorf("the neighbours took %d queries: %q", len(queries), queries)
	}
	for _, sql := range queries {
		if !strings.Contains(sql, " limit ") && !strings.Contains(sql, ".id in (") {
			t.Errorf("a query reads the whole list: %s", sql)
		}
	}
}

// A page that the policy closes on each side gives up, rather than ask it about the whole list.
func TestAPolicyThatRefusesEachNeighbourIsAskedAboutAHundredOnEachSide(t *testing.T) {
	asked := 0
	ownAlone := func(comment *models.Comment) auth.Ability[models.User] {
		return func(context.Context, *models.User) error {
			asked++
			return auth.Allow(comment.ID == 150)
		}
	}
	comments := halogen.For[models.User]().NewResource[models.Comment]().WithoutTenantScope().
		Policy(halogen.Policy[models.Comment, models.User]{ViewAny: policies.ViewAnyComments, Create: policies.CreateComment, Update: ownAlone, Delete: ownAlone}).
		Table(func(c *models.Comment) *table.Table { return table.New(table.NewTextColumn(&c.Body)) })
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("audit", policies.ViewPanel).Renderer(renderer).Resources(comments)
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, panel)
	}))
	for i := range 300 {
		comment := client.Find[models.Comment](1)
		comment.ID, comment.CreatedAt = 0, comment.CreatedAt.Add(time.Duration(i)*time.Minute)
		if err := model.Create(client.Context(), &comment); err != nil {
			t.Fatal(err)
		}
	}
	page := tests.As(t, client, models.RoleAdmin).Get("/audit/comments/150/edit?list=").AssertOK()
	asked = 0
	page.ReloadOnly("recordNavigation").AssertOK().AssertProp("recordNavigation.next", nil).AssertProp("recordNavigation.previous", nil)
	if asked < 200 || asked > 210 {
		t.Errorf("the page asked the policy %d times", asked)
	}
}
