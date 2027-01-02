package halogen_test

import (
	"context"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func longReads(name string) *halogen.Lens[article, editor] {
	return halogen.For[editor]().NewLens[article](name).
		Table(func(a *article) *table.Table { return table.New(table.NewTextColumn(&a.Title)) })
}

func TestAResourceRefusesALensThatItCantList(t *testing.T) {
	policy := openTo[article]()
	policy.Reorder = func() auth.Ability[editor] { return editors() }
	listed := halogen.For[editor]().NewResource[article]().Policy(policy).
		Table(func(a *article) *table.Table {
			return table.New(table.NewTextColumn(&a.Title)).Tabs(table.NewTab("all"), table.NewTab("drafts").Filter(&a.Words, 0))
		})
	err := hooks(listed.Lenses(
		longReads("Long Reads"),
		longReads("edit"),
		longReads("recent"),
		longReads("recent"),
		longReads("drafts"),
		longReads("unnamed").Label(" "),
		halogen.For[editor]().NewLens[article]("bare"),
		halogen.For[editor]().NewLens[article]("ranked").Table(func(a *article) *table.Table {
			return table.New(table.NewTextColumn(&a.Title)).Reorderable(&a.Words).WithoutPagination().DefaultSortBy(table.NewSort(&a.Words, table.SortDirectionAsc))
		}),
	)).Boot()
	if err == nil {
		t.Fatal("the resource booted")
	}
	for _, want := range []string{
		`its Long Reads lens: its name isn't in kebab case: give NewLens one that is, such as "long-reads"`,
		"its edit lens: it has the name of one of a record's own routes, which would shadow it: give NewLens another",
		"its recent lens: it is declared twice: give each its own name",
		"its drafts lens: it has the name of one of the list's tabs, and a program reads both by name: give NewLens another",
		"its unnamed lens: it has an empty label: give it one with Label, or drop Label to keep its name's",
		"its bare lens: it has no table: give it one with Table",
		"its ranked lens: it can't reorder its records",
	} {
		if !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, err)
		}
	}
	// A clone boots the lenses that it is left with.
	if err := hooks(listed.Clone().Lenses(longReads("recent"))).Boot(); err != nil {
		t.Errorf("a clone with a lens of its own doesn't boot: %v", err)
	}
}

func TestAPanelNamesTheLensOfAProblem(t *testing.T) {
	articles := halogen.For[editor]().NewResource[article]().Policy(openTo[article]()).
		Table(func(a *article) *table.Table { return table.New(table.NewTextColumn(&a.Title)) }).
		Form(func(a *article) *form.Form { return form.New(form.NewTextInput(&a.Title)) }).
		Lenses(longReads("remarks").Icon("not-a-lucide-icon"))
	remarks := halogen.For[editor]().NewResource[remark]().Policy(openTo[remark]()).
		Table(func(r *remark) *table.Table { return table.New(table.NewTextColumn(&r.Body)) }).
		Form(func(r *remark) *form.Form { return form.New(form.NewTextInput(&r.Body)) }).
		ParentResource(articles, func(r *remark) **article { return &r.Article })

	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{
		halogen.NewPanel("admin", editors).Renderer(halogentest.NewFixtureRenderer()).Resources(articles, remarks),
	}})
	if err == nil {
		t.Fatal("the application started")
	}
	for _, want := range []string{
		"the admin panel's articles resource's remarks lens has the name of the remarks resource nested under its records",
		`the admin panel's articles resource's remarks lens names the icon "not-a-lucide-icon"`,
	} {
		if !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, err)
		}
	}
}

func TestALensOpensOnlyForTheUsersWhomItIsFor(t *testing.T) {
	allowed := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	first := func() auth.Ability[staffer] {
		return func(_ context.Context, user *staffer) error { return auth.Allow(user.ID == 1) }
	}
	website := halogen.NewCluster("Website")
	tags := lister("tags", anyone).Cluster(website).
		Lenses(halogen.For[staffer]().NewLens[tag]("unused").VisibleFor(first).
			Table(func(p *tag) *table.Table { return table.New(table.NewTextColumn(&p.Name)) }))
	settings := halogen.NewPage[preferences]("Settings", allowed).Cluster(website).
		Form(func(p *preferences) *form.Form { return form.New(form.NewTextInput(&p.Theme)) })
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{
		halogen.NewPanel("admin", allowed).Renderer(halogentest.NewFixtureRenderer()).Resources(tags).Pages(settings),
	}})

	for id, want := range map[int64]int{1: 3, 2: 2} {
		items := client.ActingAs(&staffer{ID: id}).Get("/admin/website/settings").AssertOK().Prop[[]schema.SubNavigationItem]("subNavigation")
		if len(items) != want {
			t.Errorf("the sub-navigation of %d is %+v", id, items)
		}
	}
	client.ActingAs(&staffer{ID: 2}).Get("/admin/website/tags/lenses/unused").AssertForbidden()
}

func TestAClustersSubNavigationListsALensAfterItsResource(t *testing.T) {
	allowed := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	website := halogen.NewCluster("Website")
	tags := lister("tags", anyone).Cluster(website).
		Lenses(halogen.For[staffer]().NewLens[tag]("unused").Label("Unused tags").Icon(schema.IconTag).
			Table(func(p *tag) *table.Table { return table.New(table.NewTextColumn(&p.Name)) }))
	settings := halogen.NewPage[preferences]("Settings", allowed).Cluster(website).
		Form(func(p *preferences) *form.Form { return form.New(form.NewTextInput(&p.Theme)) })
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{
		halogen.NewPanel("admin", allowed).Renderer(halogentest.NewFixtureRenderer()).Resources(tags).Pages(settings),
	}})

	items := client.ActingAs(&staffer{ID: 1}).Get("/admin/website/settings").AssertOK().Prop[[]schema.SubNavigationItem]("subNavigation")
	list := slices.IndexFunc(items, func(item schema.SubNavigationItem) bool { return item.URL == "/admin/website/tags" })
	if len(items) != 3 || list < 0 || list+1 == len(items) {
		t.Fatalf("the cluster's sub-navigation is %+v", items)
	}
	if lens := items[list+1]; lens.Label != "Unused tags" || lens.Icon != schema.IconTag || lens.URL != "/admin/website/tags/lenses/unused" || lens.IsActive != nil {
		t.Errorf("the tags are followed by %+v", lens)
	}
}
