package halogen_test

import (
	"context"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/storage"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	infolist "halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type shelve struct{ archive }

func (shelve) Definition(d *action.Definition[entry, struct{}]) *action.Definition[entry, struct{}] {
	return d.Name("put-away")
}

func TestAnEntryShowsTheActionOfItsTypeWhateverItsName(t *testing.T) {
	shown := func(e *entry) *infolist.Infolist {
		return infolist.New(infolist.NewTextEntry(&e.Title).SuffixAction[shelve]())
	}
	resource := func() *halogen.Resource[entry, user] {
		return panels.NewResource[entry]().
			Policy(open[entry]()).
			Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) }).
			Infolist(shown)
	}

	if err := hooks(resource().RecordActions(action.NewRecordAction(shelve{}))).Boot(); err != nil {
		t.Fatal(err)
	}
	err := hooks(resource().RecordActions(action.NewRecordAction(archive{}))).Boot()
	if want := "its infolist's title entry shows the halogen_test.shelve action, which isn't one of its record actions"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot error doesn't say %q:\n%v", want, err)
	}
}

type bookmark struct{}

func (bookmark) Definition(d *action.Definition[clipping, struct{}]) *action.Definition[clipping, struct{}] {
	return d.VisibleFunc(func(c *clipping) bool { return c.Note != "" })
}

func (bookmark) Authorize(context.Context, *staffer, *clipping) error { return nil }

func (bookmark) Handle(context.Context, *clipping, *staffer, struct{}) (*action.Result, error) {
	return action.None(), nil
}

func TestASectionsHeaderShowsTheRecordActionsThatTheRecordOffers(t *testing.T) {
	store := editableClippings{
		clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}, {Name: "hue.png"}}},
		versions:  map[string]string{},
	}
	renderer := halogentest.NewFixtureRenderer()
	resource := clippingResource(store).WithoutCreatePage().
		RecordActions(action.NewRecordAction(bookmark{})).EditHeaderActions().
		Infolist(func(c *clipping) *infolist.Infolist {
			return infolist.New(form.NewSection("Source").
				HeaderActions(
					infolist.HeaderAction[bookmark](),
					infolist.HeaderURLAction(action.NewURLAction[clipping]("Open").URLFunc(func(_ context.Context, c *clipping) (string, error) {
						if c.Note == "" {
							return "", nil
						}
						return "https://images.example/" + c.Name, nil
					})),
				).
				Schema(infolist.NewTextEntry(&c.Note)))
		})
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).Resources(resource)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.ActingAs(&staffer{ID: 1})

	header := "resource.infolist.components.0.headerActions"
	editor.Get("/admin/clippings/hanoi.png").AssertOK().
		AssertProp(header+".0.action.name", "bookmark").
		AssertProp(header+".0.state", map[string]any{}).
		AssertProp(header+".1.state.url", "https://images.example/hanoi.png")
	// The record hides bookmark, and gives the URL action no URL.
	editor.Get("/admin/clippings/hue.png").AssertOK().AssertProp(header, []any{})
}

func TestASectionsHeaderRefusesARecordActionThatTheResourceDoesntOffer(t *testing.T) {
	err := hooks(panels.NewResource[entry]().
		Policy(open[entry]()).
		Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) }).
		Infolist(func(e *entry) *infolist.Infolist {
			return infolist.New(form.NewSection("Shelf").HeaderActions(infolist.HeaderAction[shelve]()).Schema(infolist.NewTextEntry(&e.Title)))
		}).
		RecordActions(action.NewRecordAction(archive{}))).Boot()
	if want := "its infolist's section shows the halogen_test.shelve action in its header, which isn't one of its record actions"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot error doesn't say %q:\n%v", want, err)
	}
	err = hooks(panels.NewResource[entry]().
		Policy(open[entry]()).
		Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) }).
		Form(func(e *entry) *form.Form {
			return form.New(form.NewSection("Shelf").HeaderActions(infolist.HeaderAction[archive]()).Schema(form.NewTextInput(&e.Title)))
		})).Boot()
	if want := "section's header has a record action, which only an infolist's section shows"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot error doesn't say %q:\n%v", want, err)
	}
}

func TestAViewPageLeavesOutTheLayoutsAndTheMissingImagesOfItsRecord(t *testing.T) {
	store := editableClippings{
		clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}, {Name: "hue.png"}}},
		versions:  map[string]string{},
	}
	renderer := halogentest.NewFixtureRenderer()
	resource := clippingResource(store).WithoutCreatePage().RecordActions().EditHeaderActions().ViewHeaderActions().
		Infolist(func(c *clipping) *infolist.Infolist {
			return infolist.New(
				infolist.NewImageEntry(&c.Name).Decorative().Disk("public").CheckFileExistence(),
				form.NewSection("Caption").VisibleFunc(func(c *clipping) bool { return c.Note != "" }).Schema(infolist.NewTextEntry(&c.Note)),
			)
		})
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).Resources(resource)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}, laraveltest.FakeDisk("public"))
	ctx := client.Context()
	if err := storage.Use("public").Put(ctx, "hanoi.png", []byte("png")); err != nil {
		t.Fatal(err)
	}
	editor := client.ActingAs(&staffer{ID: 1})

	editor.Get("/admin/clippings/hanoi.png").AssertOK().
		AssertProp("record.note", "Old Quarter").
		AssertProp("resource.infolist.components.1.heading", "Caption").
		AssertInertiaMatches(func(props *webtest.JSON) {
			props.Where("record.name", func(url string) bool { return strings.HasSuffix(url, "hanoi.png") }).Etc()
		})
	editor.Get("/admin/clippings/hue.png").AssertOK().
		AssertProp("record.name", nil).
		AssertPropMissing("record.note").
		AssertPropMissing("resource.infolist.components.1")
}

func TestAViewPageShowsACalloutWhileItsConditionHoldsOnTheRecord(t *testing.T) {
	store := editableClippings{
		clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}, {Name: "hue.png"}}},
		versions:  map[string]string{},
	}
	resource := clippingResource(store).WithoutCreatePage().WithoutEditPage().RecordActions().ViewHeaderActions().
		Infolist(func(c *clipping) *infolist.Infolist {
			return infolist.New(
				infolist.NewTextEntry(&c.Name),
				form.NewCallout("Without a caption").HiddenWhen(form.Field(&c.Note).Filled()),
				form.NewSection("Caption").VisibleWhen(form.Field(&c.Note).Filled()).Schema(infolist.NewTextEntry(&c.Note)),
			)
		})
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).Resources(resource)
	editor := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1})

	editor.Get("/admin/clippings/hanoi.png").AssertOK().
		AssertProp("record.note", "Old Quarter").
		AssertProp("resource.infolist.components.1.heading", "Caption").
		AssertPropMissing("resource.infolist.components.1.visibleWhen").
		AssertPropMissing("resource.infolist.components.2")
	editor.Get("/admin/clippings/hue.png").AssertOK().
		AssertPropMissing("record.note").
		AssertProp("resource.infolist.components.1.heading", "Without a caption").
		AssertPropMissing("resource.infolist.components.2")
}

func TestAnHTMLEntryShowsItsImagesByTheURLsOfTheirDisk(t *testing.T) {
	note := `<p>Old Quarter</p><img data-id="notes/map.png" alt="Map"><script>alert(1)</script>`
	store := foundClippings{clippings{rows: []clipping{{Name: "hanoi.png", Note: note}}}}
	show := func(shown func(c *clipping) *infolist.TextEntry) string {
		resource := clippingResource(store).WithoutCreatePage().WithoutEditPage().RecordActions().ViewHeaderActions().
			Infolist(func(c *clipping) *infolist.Infolist { return infolist.New(shown(c)) })
		panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
			Renderer(halogentest.NewFixtureRenderer()).Resources(resource)
		client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}, laraveltest.FakeDisk("public", "local"))

		return client.ActingAs(&staffer{ID: 1}).Get("/admin/clippings/hanoi.png").AssertOK().Prop[string]("record.note")
	}

	public := show(func(c *clipping) *infolist.TextEntry {
		return infolist.NewTextEntry(&c.Note).HTML().FileAttachmentsDisk("public")
	})
	if !strings.Contains(public, `/notes/map.png">`) || strings.Contains(public, "signature=") || strings.Contains(public, "script") {
		t.Errorf("the public disk's image shows as %s", public)
	}
	private := show(func(c *clipping) *infolist.TextEntry {
		return infolist.NewTextEntry(&c.Note).HTML().FileAttachmentsDisk("local")
	})
	if !strings.Contains(private, "signature=") {
		t.Errorf("the private disk's image shows as %s", private)
	}
	signed := show(func(c *clipping) *infolist.TextEntry {
		return infolist.NewTextEntry(&c.Note).HTML().FileAttachmentsDisk("public").FileAttachmentsVisibility(schema.FileVisibilityPrivate)
	})
	if !strings.Contains(signed, "signature=") {
		t.Errorf("the private files of the public disk show as %s", signed)
	}
	if stored := show(func(c *clipping) *infolist.TextEntry { return infolist.NewTextEntry(&c.Note).HTML() }); strings.Contains(stored, "src=") {
		t.Errorf("an entry without a disk shows %s", stored)
	}
}

func TestAViewPageWithAnInfolistKeepsItsClustersBreadcrumb(t *testing.T) {
	store := foundClippings{clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}}}
	resource := clippingResource(store).WithoutCreatePage().WithoutEditPage().RecordActions().ViewHeaderActions().
		Cluster(halogen.NewCluster("Library")).
		Infolist(func(c *clipping) *infolist.Infolist { return infolist.New(infolist.NewTextEntry(&c.Note)) })
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).Resources(resource)
	editor := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1})

	editor.Get("/admin/library/clippings/hanoi.png").AssertOK().AssertProp("resource.breadcrumbs.0.title", "Library")
	editor.Get("/admin/library/clippings/hanoi.png/record-view").AssertOK().AssertJSONPath("resource.breadcrumbs.0.title", "Library")
}
