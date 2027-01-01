package entries_test

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"html"
	"net/http"
	"reflect"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/numeric"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type author struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

type comment struct {
	ID       int64   `json:"id"`
	PostID   int64   `json:"post_id"`
	Body     string  `json:"body"`
	AuthorID int64   `json:"author_id"`
	Author   *author `json:"author,omitzero" model:"belongs_to"`
}

type post struct {
	ID       int64              `json:"id"`
	Title    string             `json:"title"`
	Slug     string             `json:"slug"`
	Content  string             `json:"content"`
	Cover    *string            `json:"cover"`
	AuthorID int64              `json:"author_id"`
	Author   *author            `json:"author,omitzero" model:"belongs_to"`
	Comments []comment          `json:"comments,omitzero" model:"has_many"`
	Pinned   db.JSON[[]comment] `json:"pinned"`
}

type user struct{ ID int64 }

type publish struct{}

func (user) AuthIdentifier() string    { return "" }
func (user) AuthPassword() string      { return "" }
func (user) AuthRememberToken() string { return "" }

func infolist(t *testing.T, build func(p *post) *entries.Infolist) (bind.Infolist, error) {
	t.Helper()
	probe, p := bind.NewProbe[post]()

	return build(p).BindInfolist(probe)
}

func bound(t *testing.T, build func(p *post) *entries.Infolist) bind.Infolist {
	t.Helper()
	shown, err := infolist(t, build)
	if err != nil {
		t.Fatal(err)
	}

	return shown
}

func wantProblem(t *testing.T, err error, words string) {
	t.Helper()
	if err == nil || !strings.Contains(err.Error(), words) {
		t.Fatalf("the problem is %v, which doesn't say %q", err, words)
	}
}

func TestAClampedEntryKeepsItsOwnWrap(t *testing.T) {
	shown := bound(t, func(p *post) *entries.Infolist {
		return entries.New(
			entries.NewTextEntry(&p.Title).LineClamp(2),
			entries.NewTextEntry(&p.Content).LineClamp(3).WithoutWrap(),
		)
	})
	for i, want := range []map[string]any{{"lineClamp": 2.0, "wrap": nil}, {"lineClamp": 3.0, "wrap": false}} {
		encoded, err := json.Marshal(shown.Schema.Components[i])
		if err != nil {
			t.Fatal(err)
		}
		var entry map[string]any
		if err := json.Unmarshal(encoded, &entry); err != nil {
			t.Fatal(err)
		}
		for prop, value := range want {
			if entry[prop] != value {
				t.Errorf("the entry %d's %s is %v, want %v", i, prop, entry[prop], value)
			}
		}
	}
}

func TestARelatedOrComputedEntryFormatsWhatItsTypeHolds(t *testing.T) {
	bound(t, func(p *post) *entries.Infolist {
		return entries.New(
			entries.NewComputedTextEntry("published", func(context.Context, *post) time.Time { return time.Now() }).Date().Timezone("Asia/Ho_Chi_Minh"),
			entries.NewTextEntry(&p.Author.Name).Markdown(),
			entries.NewRelationshipTextEntry(&p.Comments, func(c *comment) *string { return &c.Body }).Bulleted().LimitList(2).ExpandableLimitedList(),
		)
	})
}

func TestAnImageWithoutATextAlternativeStopsTheBoot(t *testing.T) {
	_, err := infolist(t, func(p *post) *entries.Infolist { return entries.New(entries.NewImageEntry(&p.Cover)) })

	wantProblem(t, err, "describe them with Alt, or mark them Decorative")
}

func TestAnEntryRefusesAColumnThatDoesntHoldWhatItShows(t *testing.T) {
	tests := map[string]struct {
		build func(p *post) *entries.Infolist
		want  string
	}{
		"no visible lines": {
			func(p *post) *entries.Infolist { return entries.New(entries.NewTextEntry(&p.Title).LineClamp(0)) },
			"LineClamp needs 1 to 255 lines",
		},
		"no characters": {
			func(p *post) *entries.Infolist { return entries.New(entries.NewTextEntry(&p.Title).Limit(0)) },
			"the title entry's Limit needs at least 1 character, got 0",
		},
		"attachments of text": {
			func(p *post) *entries.Infolist {
				return entries.New(entries.NewTextEntry(&p.Content).Markdown().FileAttachmentsDisk("public"))
			},
			"the content entry's FileAttachmentsDisk and FileAttachmentsVisibility read the images of HTML, which it doesn't render: add HTML",
		},
		"private images of a related record": {
			func(p *post) *entries.Infolist {
				return entries.New(entries.NewTextEntry(&p.Author.Name).HTML().FileAttachmentsDisk("local"))
			},
			"the author__name entry shows images of a private disk, whose links go to those who may view the record that holds them: show a column of the record itself",
		},
		"a custom block of Markdown": {
			func(p *post) *entries.Infolist {
				return entries.New(entries.NewTextEntry(&p.Content).Markdown().CustomBlock(quote))
			},
			"the content entry's CustomBlock shows a block of HTML, which it doesn't render: add HTML",
		},
		"Markdown of a related number": {
			func(p *post) *entries.Infolist {
				return entries.New(entries.NewTextEntry(&p.Author.ID).Markdown())
			},
			"the author__id entry, whose type is int64, holds no text",
		},
		"bullets of one related record": {
			func(p *post) *entries.Infolist {
				return entries.New(entries.NewTextEntry(&p.Author.Name).Bulleted())
			},
			"the author__name entry, whose type is string, holds no list",
		},
		"a date of related records": {
			func(p *post) *entries.Infolist {
				return entries.New(entries.NewRelationshipTextEntry(&p.Comments, func(c *comment) *string { return &c.Body }).Date())
			},
			"the comments__body entry, whose type is []string, shows a date",
		},
		"a date of a computed number": {
			func(p *post) *entries.Infolist {
				return entries.New(entries.NewComputedTextEntry("words", func(_ context.Context, p *post) int { return len(p.Content) }).Date())
			},
			"the words entry, whose type is int, shows a date",
		},
		"Markdown of an untyped value": {
			func(p *post) *entries.Infolist {
				return entries.New(entries.NewComputedTextEntry("summary", func(_ context.Context, p *post) any { return p.Content }).Markdown())
			},
			"the summary entry, whose type is interface {}, holds no text",
		},
		"Markdown of a number": {
			func(p *post) *entries.Infolist { return entries.New(entries.NewTextEntry(&p.AuthorID).Markdown()) },
			"the author_id entry, whose type is int64, holds no text, which Markdown, HTML, Words and Separator show",
		},
		"a date of text": {
			func(p *post) *entries.Infolist { return entries.New(entries.NewTextEntry(&p.Title).Date()) },
			"the title entry, whose type is string, shows a date, which only a time.Time or a date.Date column holds",
		},
		"a time zone of text": {
			func(p *post) *entries.Infolist {
				return entries.New(entries.NewTextEntry(&p.Title).Timezone("Asia/Ho_Chi_Minh"))
			},
			"the title entry, whose type is string, shows a time in a time zone, which only a time.Time column holds",
		},
		"bullets of text": {
			func(p *post) *entries.Infolist { return entries.New(entries.NewTextEntry(&p.Content).Bulleted()) },
			"the content entry, whose type is string, holds no list",
		},
		"colors of a number": {
			func(p *post) *entries.Infolist { return entries.New(entries.NewColorEntry(&p.AuthorID)) },
			"the author_id entry shows CSS colors, which its column, whose type is int64, doesn't hold",
		},
		"wrapped swatches of one color": {
			func(p *post) *entries.Infolist { return entries.New(entries.NewColorEntry(&p.Cover).Wrap()) },
			"the cover entry shows one color, which Wrap doesn't apply to",
		},
		"yes or no of text": {
			func(p *post) *entries.Infolist { return entries.New(entries.NewIconEntry(&p.Title).Boolean()) },
			"the title entry, whose type is string, shows yes or no, which only a bool column holds",
		},
		"pairs of text": {
			func(p *post) *entries.Infolist { return entries.New(entries.NewKeyValueEntry(&p.Content)) },
			"the content entry shows pairs of text, which its column, of type string, doesn't hold",
		},
		"items of text": {
			func(p *post) *entries.Infolist {
				return entries.New(entries.NewRepeatableEntry(&p.Content).Schema(func(c *comment) []form.Component {
					return []form.Component{entries.NewTextEntry(&c.Body)}
				}))
			},
			"the content entry repeats a list of items, which its column, of type string, doesn't hold",
		},
		"items of another type": {
			func(p *post) *entries.Infolist {
				return entries.New(entries.NewRepeatableEntry(&p.Pinned).Schema(func(a *author) []form.Component {
					return []form.Component{entries.NewTextEntry(&a.Name)}
				}))
			},
			"the pinned entry's items are entries_test.comment, but its Schema reads a *entries_test.author",
		},
	}
	for name, test := range tests {
		t.Run(name, func(t *testing.T) {
			_, err := infolist(t, test.build)

			wantProblem(t, err, test.want)
		})
	}
}

func TestAStackedImagesRingIsAtMostEightPixels(t *testing.T) {
	_, err := infolist(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewImageEntry(&p.Cover).Decorative().Ring(9))
	})

	wantProblem(t, err, "at most 8 pixels")
}

func TestAnInfolistHoldsNoField(t *testing.T) {
	_, err := infolist(t, func(p *post) *entries.Infolist { return entries.New(form.NewTextInput(&p.Title)) })

	wantProblem(t, err, "holds the title field")
}

func TestAFormsEntryTakesNeitherAnAudienceNorARecordsVisibilityNorASuffixAction(t *testing.T) {
	never := func() auth.Ability[user] {
		return func(context.Context, *user) error { return auth.Deny("Editors alone.") }
	}
	for name, entry := range map[string]func(p *post) form.Component{
		"VisibleFor": func(p *post) form.Component { return entries.NewTextEntry(&p.Title).VisibleFor(never) },
		"VisibleFunc": func(p *post) form.Component {
			return entries.NewTextEntry(&p.Title).VisibleFunc(func(*post) bool { return true })
		},
		"SuffixAction": func(p *post) form.Component { return entries.NewTextEntry(&p.Title).SuffixAction[publish]() },
	} {
		probe, p := bind.NewProbe[post]()
		_, err := form.New(entry(p)).BindForm(probe)

		if err == nil || !strings.Contains(err.Error(), "apply on the View page") {
			t.Errorf("%s: the problem is %v", name, err)
		}
	}
}

func TestImagesAndRepeatedItemsShowOnTheViewPageAlone(t *testing.T) {
	probe, p := bind.NewProbe[post]()
	_, err := form.New(
		entries.NewImageEntry(&p.Cover).Decorative(),
		entries.NewRelationshipRepeatableEntry(&p.Comments).Schema(func(c *comment) []form.Component {
			return []form.Component{entries.NewTextEntry(&c.Body)}
		}),
	).BindForm(probe)

	wantProblem(t, err, "shows images on the View page")
	wantProblem(t, err, "the comments entry shows related records, which the View page loads with its record")
}

func TestALazySectionIsAnInfolists(t *testing.T) {
	probe, p := bind.NewProbe[post]()
	_, err := form.New(form.NewSection("Activity").Lazy().Schema(entries.NewTextEntry(&p.Title))).BindForm(probe)

	wantProblem(t, err, "only an infolist's section is")
}

func TestALazySectionKeysItsEntriesByItsHeading(t *testing.T) {
	shown := bound(t, func(p *post) *entries.Infolist {
		return entries.New(
			entries.NewTextEntry(&p.Title),
			form.NewSection("Reader activity").Lazy().Schema(entries.NewTextEntry(&p.Slug)),
		)
	})

	lazy := map[string]string{}
	for _, entry := range shown.Entries {
		lazy[entry.Name] = entry.Lazy
	}
	if lazy["title"] != "" || lazy["slug"] != "reader-activity" {
		t.Fatalf("the entries' lazy sections are %v", lazy)
	}
}

func TestAnEntryInsideALayoutHidesOnItsPages(t *testing.T) {
	probe, p := bind.NewProbe[post]()
	bound, err := form.New(form.NewSection("Stats").HiddenOn(schema.OperationCreate).Schema(
		entries.NewTextEntry(&p.Title).HiddenOn(schema.OperationEdit),
	)).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}

	if entry := bound.Entries[0]; !entry.IsHiddenOn(schema.OperationCreate) || !entry.IsHiddenOn(schema.OperationEdit) || entry.IsHiddenOn(schema.OperationView) {
		t.Fatalf("the entry hides on %v", entry.HiddenOn)
	}
}

func TestARelationshipsEntryReadsTheRelatedRecordsColumn(t *testing.T) {
	shown := bound(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewTextEntry(&p.Author.Name), entries.NewRelationshipTextEntry(&p.Comments, func(c *comment) *string { return &c.Body }))
	})

	values := map[string]any{}
	attributes := schema.ResourceRecord{
		"author":   []byte(`{"id":1,"name":"Ada Lovelace"}`),
		"comments": []byte(`[{"body":"First"},{"body":null},{"body":"Second"}]`),
	}
	for _, entry := range shown.Entries {
		if len(entry.Relations) != 1 {
			t.Errorf("the %s entry loads %v", entry.Name, entry.Relations)
		}
		value, err := entry.State(context.Background(), &post{}, attributes)
		if err != nil {
			t.Fatal(err)
		}
		values[entry.Name] = value
	}
	encoded, _ := json.Marshal(values, json.Deterministic(true))
	if string(encoded) != `{"author__name":"Ada Lovelace","comments__body":["First","Second"]}` {
		t.Fatalf("the states are %s", encoded)
	}
}

func TestAComputedEntryReadsItsOwnModel(t *testing.T) {
	_, err := infolist(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewComputedTextEntry("words", func(context.Context, *author) any { return 0 }))
	})

	wantProblem(t, err, "write its function over *post")
}

func TestALoadedEntryShowsWhatItsLoadReadsForTheRecordsKey(t *testing.T) {
	views := func(_ context.Context, keys []string) (map[string]int, error) {
		found := map[string]int{}
		for _, key := range keys {
			if key == "rust" {
				found[key] = 42
			}
		}
		return found, nil
	}
	slug := func(p *post) string { return p.Slug }
	shown := bound(t, func(*post) *entries.Infolist {
		return entries.New(entries.NewLoadedTextEntry("views", slug, views).Numeric(0))
	})
	for slug, want := range map[string]any{"rust": 42, "go": nil} {
		got, err := shown.Entries[0].State(context.Background(), &post{Slug: slug}, schema.ResourceRecord{})
		if err != nil {
			t.Fatal(err)
		}
		if got != want {
			t.Errorf("the entry of %q shows %v", slug, got)
		}
	}

	probe, _ := bind.NewProbe[post]()
	_, err := form.New(entries.NewLoadedTextEntry("views", slug, views)).BindForm(probe)
	wantProblem(t, err, "the views entry loads its value from another service")
}

func TestALoadedFileEntryShowsThePathsThatItsLoadReadsForTheRecordsKey(t *testing.T) {
	contracts := func(_ context.Context, keys []string) (map[string][]entries.EntryFile, error) {
		return map[string][]entries.EntryFile{"rust": {{Path: "contracts/1.pdf", Name: "Contract.pdf"}, {Path: "contracts/2.pdf"}}}, nil
	}
	slug := func(p *post) string { return p.Slug }
	shown := bound(t, func(*post) *entries.Infolist {
		return entries.New(entries.NewLoadedFileEntry("contracts", slug, contracts).Disk("local"))
	})
	for slug, want := range map[string]any{"rust": []any{"contracts/1.pdf", "contracts/2.pdf"}, "go": []any{}} {
		got, err := shown.Entries[0].State(files.ReadingEveryPath(t.Context()), &post{Slug: slug}, schema.ResourceRecord{})
		if err != nil {
			t.Fatal(err)
		}
		if !reflect.DeepEqual(got, want) {
			t.Errorf("the entry of %q shows %#v", slug, got)
		}
	}

	_, err := infolist(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewLoadedFileEntry("contracts", slug, contracts).Disk("local").FileNames(&p.Title))
	})
	wantProblem(t, err, "the contracts entry names its files in its load: drop its FileNames")
}

func TestAnEntryLinksOnlyOverTheWebMailOrThePhone(t *testing.T) {
	shown := bound(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewTextEntry(&p.Slug).URLFunc(func(_ context.Context, p *post) (string, error) { return p.Slug, nil }))
	})

	for location, want := range map[string]string{
		"/blog/rust":             "/blog/rust",
		"https://example.com":    "https://example.com",
		"mailto:desk@forge.test": "mailto:desk@forge.test",
		"javascript:alert(1)":    "",
		"":                       "",
	} {
		if got, err := shown.Entries[0].URL(t.Context(), &post{Slug: location}); err != nil || got != want {
			t.Errorf("%q links to %q (%v)", location, got, err)
		}
	}
}

func TestMarkdownAndHTMLRenderSanitizedOnTheServer(t *testing.T) {
	shown := bound(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewTextEntry(&p.Content).Markdown(), entries.NewTextEntry(&p.Title).HTML())
	})

	attributes := schema.ResourceRecord{
		"content": []byte(`"A **year** <script>alert(1)</script>"`),
		"title":   []byte(`"<p onclick=\"x()\">Rust</p><script>alert(1)</script>"`),
	}
	for _, entry := range shown.Entries {
		value, err := entry.State(context.Background(), &post{}, attributes)
		if err != nil {
			t.Fatal(err)
		}
		if shown := value.(string); strings.Contains(shown, "script") || strings.Contains(shown, "onclick") {
			t.Errorf("the %s entry shows %s", entry.Name, shown)
		}
	}
}

type body string

func TestHTMLRendersTheTextOfWhateverTypeHoldsIt(t *testing.T) {
	stored := `<p class="lead">Hi</p>`
	shown := bound(t, func(*post) *entries.Infolist {
		return entries.New(
			entries.NewComputedTextEntry("pointer", func(context.Context, *post) *string { return &stored }).HTML(),
			entries.NewComputedTextEntry("named", func(context.Context, *post) body { return body(stored) }).HTML(),
			entries.NewComputedTextEntry("empty", func(context.Context, *post) *string { return nil }).HTML(),
		)
	})

	for i, want := range []any{"<p>Hi</p>", "<p>Hi</p>", nil} {
		value, err := shown.Entries[i].State(t.Context(), &post{}, nil)
		if err != nil {
			t.Fatal(err)
		}
		if value != want {
			t.Errorf("the %s entry shows %v, want %v", shown.Entries[i].Name, value, want)
		}
	}
}

func TestEntriesOfOneColumnShowItAsTheOneWithHTMLRendersIt(t *testing.T) {
	attributes := schema.ResourceRecord{"content": []byte(`"<p class=\"lead\">Hi</p>"`)}
	for name, build := range map[string]func(p *post) *entries.Infolist{
		"HTML first": func(p *post) *entries.Infolist {
			return entries.New(entries.NewTextEntry(&p.Content).HTML(), entries.NewTextEntry(&p.Content).Limit(40))
		},
		"plain first": func(p *post) *entries.Infolist {
			return entries.New(entries.NewTextEntry(&p.Content).Limit(40), entries.NewTextEntry(&p.Content).HTML())
		},
		"a lazy section": func(p *post) *entries.Infolist {
			return entries.New(entries.NewTextEntry(&p.Content).HTML(), form.NewSection("Source").Lazy().Schema(entries.NewTextEntry(&p.Content)))
		},
	} {
		for i, entry := range bound(t, build).Entries {
			if value, err := entry.State(t.Context(), &post{}, attributes); err != nil || value != "<p>Hi</p>" {
				t.Errorf("%s: entry %d shows %v (%v)", name, i, value, err)
			}
		}
	}
}

type quoteConfig struct {
	Source string `json:"source"`
}

var quote = form.NewCustomBlock("quote", "Quote", func(context.Context, *quoteConfig) ([]form.Component, error) {
	return nil, nil
}).RenderFunc(func(_ context.Context, c *quoteConfig) (string, error) {
	return "<aside>" + html.EscapeString(c.Source) + "</aside>", nil
})

func TestHTMLShowsTheCustomBlocksThatTheEntryDeclares(t *testing.T) {
	shown := bound(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewTextEntry(&p.Content).HTML().CustomBlock(quote), entries.NewTextEntry(&p.Title).HTML())
	})

	content := []byte(`"<p>Hi</p><div data-type=\"customBlock\" data-id=\"quote\" data-config=\"{&quot;source&quot;:&quot;<Ada>&quot;}\"></div>"`)
	attributes := schema.ResourceRecord{"content": content, "title": content}
	for i, want := range []string{"<p>Hi</p><aside>&lt;Ada&gt;</aside>", "<p>Hi</p>"} {
		value, err := shown.Entries[i].State(context.Background(), &post{}, attributes)
		if err != nil || value != want {
			t.Errorf("the %s entry shows %v (%v), want %s", shown.Entries[i].Name, value, err, want)
		}
	}
}

func TestARepeatableEntryRefusesMoreItemsThanItProcesses(t *testing.T) {
	shown := bound(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewRelationshipRepeatableEntry(&p.Comments).
			MaxItemsForProcessing(1).
			Schema(func(c *comment) []form.Component { return []form.Component{entries.NewTextEntry(&c.Body)} }))
	})

	_, err := shown.Entries[0].State(context.Background(), &post{Comments: []comment{{Body: "One"}, {Body: "Two"}}}, nil)

	var failure *web.Error
	if !errors.As(err, &failure) || failure.Status != http.StatusRequestEntityTooLarge {
		t.Fatalf("the error is %v, not a 413", err)
	}
}

func TestARepeatableEntrysTableHasAColumnForEachEntry(t *testing.T) {
	_, err := infolist(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewRelationshipRepeatableEntry(&p.Comments).
			Schema(func(c *comment) []form.Component { return []form.Component{entries.NewTextEntry(&c.Body)} }).
			Table(entries.NewTableColumn("Body"), entries.NewTableColumn("Author")))
	})

	wantProblem(t, err, "has 2 columns for 1 components")

	bound(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewRelationshipRepeatableEntry(&p.Comments).
			Table(entries.NewTableColumn("Body")).
			Schema(func(c *comment) []form.Component { return []form.Component{entries.NewTextEntry(&c.Body)} }))
	})
}

func TestARepeatableEntrysColumnsFollowTheItemsSize(t *testing.T) {
	shown := bound(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewRelationshipRepeatableEntry(&p.Comments).
			ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSizeMD, 4)).
			Schema(func(c *comment) []form.Component { return []form.Component{entries.NewTextEntry(&c.Body)} }))
	})

	encoded, err := json.Marshal(shown.Schema.Components[0])
	if err != nil {
		t.Fatal(err)
	}
	if want := `"columns":{"default":1,"md":4}`; !strings.Contains(string(encoded), want) {
		t.Fatalf("the entry is %s, without %s", encoded, want)
	}
}

func TestASecondSchemaAddsToTheItemsAndASecondTableReplacesTheColumns(t *testing.T) {
	shown := bound(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewRelationshipRepeatableEntry(&p.Comments).
			Schema(func(c *comment) []form.Component { return []form.Component{entries.NewTextEntry(&c.Body)} }).
			Table(entries.NewTableColumn("Comment")).
			Schema(func(c *comment) []form.Component { return []form.Component{entries.NewTextEntry(&c.AuthorID)} }).
			Table(entries.NewTableColumn("Body"), entries.NewTableColumn("Author")))
	})

	encoded, err := json.Marshal(shown.Schema.Components[0])
	if err != nil {
		t.Fatal(err)
	}
	var entry struct {
		Children []struct {
			Name string `json:"name"`
		} `json:"children"`
		Table []struct {
			Label string `json:"label"`
		} `json:"table"`
	}
	if err := json.Unmarshal(encoded, &entry); err != nil {
		t.Fatal(err)
	}
	if len(entry.Children) != 2 || entry.Children[0].Name != "body" || entry.Children[1].Name != "author_id" {
		t.Errorf("the items show %+v, want body then author_id", entry.Children)
	}
	if len(entry.Table) != 2 || entry.Table[0].Label != "Body" || entry.Table[1].Label != "Author" {
		t.Errorf("the table's columns are %+v, want Body and Author", entry.Table)
	}
}

func TestARepeatableEntrySendsNoChildThatTheUserMayNotSee(t *testing.T) {
	never := func() auth.Ability[user] {
		return func(context.Context, *user) error { return auth.Deny("Moderators alone.") }
	}
	shown := bound(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewRelationshipRepeatableEntry(&p.Comments).
			Schema(func(c *comment) []form.Component {
				return []form.Component{
					entries.NewTextEntry(&c.Body),
					form.NewSection("Moderation").Schema(entries.NewTextEntry(&c.AuthorID).VisibleFor(never)),
					entries.NewTextEntry(&c.PostID).VisibleFunc(func(c *comment) bool { return c.ID == 1 }),
				}
			}).
			Table(entries.NewTableColumn("Body"), entries.NewTableColumn("Moderation"), entries.NewTableColumn("Post")))
	})
	ctx := auth.WithUser(context.Background(), &user{ID: 1})

	value, err := shown.Entries[0].State(ctx, &post{Comments: []comment{{ID: 1, Body: "First", AuthorID: 7}, {ID: 2, Body: "Second", AuthorID: 7}}}, nil)
	if err != nil {
		t.Fatal(err)
	}
	states, _ := json.Marshal(value, json.Deterministic(true))
	if want := `[{"urls":{},"values":{"body":"First","post_id":0}},{"urls":{},"values":{"body":"Second"}}]`; string(states) != want {
		t.Errorf("the items are %s, want %s", states, want)
	}
	adjusted, err := bind.Adjust(ctx, shown.Adjustments, schema.Form{Components: shown.Schema.Components})
	if err != nil {
		t.Fatal(err)
	}
	var repeatable struct {
		Children []struct {
			Name string `json:"name"`
		} `json:"children"`
		Table []struct {
			Label string `json:"label"`
		} `json:"table"`
	}
	encoded, _ := json.Marshal(adjusted.Components[0])
	if err := json.Unmarshal(encoded, &repeatable); err != nil {
		t.Fatal(err)
	}
	if len(repeatable.Children) != 2 || repeatable.Children[1].Name != "post_id" || len(repeatable.Table) != 2 || repeatable.Table[1].Label != "Post" {
		t.Errorf("the items show %s", encoded)
	}
}

func TestARepeatableEntrysItemsShowNoRelationship(t *testing.T) {
	for name, build := range map[string]func(p *post) *entries.Infolist{
		"related records": func(p *post) *entries.Infolist {
			return entries.New(entries.NewRelationshipRepeatableEntry(&p.Comments).Schema(func(c *comment) []form.Component {
				return []form.Component{entries.NewTextEntry(&c.Body), entries.NewTextEntry(&c.Author.Name)}
			}))
		},
		"a JSON column's items": func(p *post) *entries.Infolist {
			return entries.New(entries.NewRepeatableEntry(&p.Pinned).Schema(func(c *comment) []form.Component {
				return []form.Component{entries.NewTextEntry(&c.Author.Name)}
			}))
		},
	} {
		_, err := infolist(t, build)
		if want := "items show their own columns alone, but its author__name entry reads their author relationship"; err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("%s: the boot error doesn't say %q:\n%v", name, want, err)
		}
	}
}

func TestAnEntrysLocaleIsALanguageTag(t *testing.T) {
	_, err := infolist(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewTextEntry(&p.ID).Money("VND").Locale("en_US_US"))
	})

	wantProblem(t, err, "locale")
}

func TestARepeatableEntrysChildrenAndHeadersReadInTheRequestsLocale(t *testing.T) {
	catalog := langtest.Words{"Comment": "Bình luận"}
	shown := bound(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewRelationshipRepeatableEntry(&p.Comments).
			Schema(func(c *comment) []form.Component {
				return []form.Component{entries.NewTextEntry(&c.Body).Label("Comment")}
			}).
			Table(entries.NewTableColumn("Comment")))
	})

	adjusted, err := bind.Adjust(catalog.In(t, "vi"), shown.Adjustments, schema.Form{Columns: shown.Schema.Columns, Components: shown.Schema.Components})
	if err != nil {
		t.Fatal(err)
	}
	var children, table []struct {
		Label string `json:"label"`
	}
	props := adjusted.Components[0].Props
	if err := json.Unmarshal(props["children"], &children); err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(props["table"], &table); err != nil {
		t.Fatal(err)
	}
	if len(children) != 1 || children[0].Label != "Bình luận" || len(table) != 1 || table[0].Label != "Bình luận" {
		t.Errorf("the entry in vi has the children %+v and the table %+v", children, table)
	}
}

func TestAnEntrysValueLabelsFromACatalogReadInTheRequestsLocale(t *testing.T) {
	catalog := langtest.Words{"Draft": "Bản nháp"}
	shown := bound(t, func(p *post) *entries.Infolist {
		return entries.New(
			entries.NewTextEntry(&p.Slug).Badge().Labels(table.ValueLabel("draft", i18n.LabelOf("Draft")), table.ValueLabel("live", "Live")),
			entries.NewIconEntry(&p.Title).Labels(table.ValueLabel("draft", i18n.LabelOf("Draft"))),
		)
	})
	labels := func(locale string) []string {
		adjusted, err := bind.Adjust(catalog.In(t, locale), shown.Adjustments, schema.Form{Columns: shown.Schema.Columns, Components: shown.Schema.Components})
		if err != nil {
			t.Fatal(err)
		}
		var words []string
		for _, component := range adjusted.Components {
			var labels []schema.ValueLabel
			if err := json.Unmarshal(component.Props["labels"], &labels); err != nil {
				t.Fatal(err)
			}
			for _, label := range labels {
				words = append(words, label.Label)
			}
		}
		return words
	}
	if got := labels("vi"); strings.Join(got, ", ") != "Bản nháp, Live, Bản nháp" {
		t.Errorf("the labels in vi are %q", got)
	}
	if got := labels("en"); strings.Join(got, ", ") != "Draft, Live, Draft" {
		t.Errorf("the labels in en are %q", got)
	}
}

type phase string

func (p phase) Label() string { return strings.ToUpper(string(p)) }

func (p phase) Color() schema.Color {
	if p == "live" {
		return schema.ColorSuccess
	}

	return schema.ColorGray
}

func (p phase) Icon() schema.Icon {
	if p == "live" {
		return schema.IconGlobe
	}

	return schema.IconPencil
}

func TestAnEnumsConstantsGiveAnEntryTheirLabelsColorsAndIcons(t *testing.T) {
	phases := []phase{"draft", "live"}
	shown := bound(t, func(p *post) *entries.Infolist {
		return entries.New(
			entries.NewTextEntry(&p.Slug).EnumLabels(phases...).EnumColors(phases...),
			entries.NewIconEntry(&p.Title).EnumLabels(phases...).EnumColors(phases...).EnumIcons(phases...),
		)
	})
	labels := `[{"label":"DRAFT","value":"draft"},{"label":"LIVE","value":"live"}]`
	colors := `[{"color":"gray","value":"draft"},{"color":"success","value":"live"}]`
	icons := `[{"icon":"pencil","value":"draft"},{"icon":"globe","value":"live"}]`
	for i, want := range []map[string]string{
		{"labels": labels, "colors": colors},
		{"labels": labels, "colors": colors, "icons": icons},
	} {
		for prop, value := range want {
			if got := string(shown.Schema.Components[i].Props[prop]); got != value {
				t.Errorf("entry %d has the %s %s, want %s", i, prop, got, value)
			}
		}
	}
}

// The View page loads the desk's count and newest ID into it.
type desk struct {
	ID          int64  `json:"id"`
	Name        string `json:"name"`
	Posts       []post `json:"posts,omitzero" model:"has_many"`
	PostsCount  *int64 `json:"posts_count,omitzero" model:"count"`
	PostsSumID  *int64 `json:"posts_sum_id,omitzero" model:"sum=posts.id"`
	PostsExists *bool  `json:"posts_exists,omitzero" model:"exists=posts"`
	PostsMaxID  *int64 `json:"posts_max_id,omitzero" model:"max=posts.id"`
	PostsMinID  *int64 `json:"posts_min_id,omitzero" model:"min=posts.id"`
}

// A ledger sums its invoices' totals, decimals, into no field of its own.
type invoice struct {
	ID       int64           `json:"id"`
	LedgerID int64           `json:"ledger_id"`
	Total    numeric.Decimal `json:"total"`
}

type ledger struct {
	ID       int64     `json:"id"`
	Invoices []invoice `json:"invoices,omitzero" model:"has_many"`
}

func TestAMissingAggregatesFieldTakesTheTypeOfItsColumn(t *testing.T) {
	probe, l := bind.NewProbe[ledger]()
	_, err := entries.New(entries.NewSumTextEntry(&l.Invoices, func(i *invoice) *numeric.Decimal { return &i.Total })).BindInfolist(probe)

	wantProblem(t, err, "add InvoicesSumTotal *numeric.Decimal `json:\"invoices_sum_total,omitzero\" model:\"sum=invoices.total\"`")

	probe, l = bind.NewProbe[ledger]()
	_, err = entries.New(entries.NewMaxTextEntry(&l.Invoices, func(i *invoice) *numeric.Decimal { return &i.Total })).BindInfolist(probe)

	wantProblem(t, err, "add InvoicesMaxTotal *numeric.Decimal `json:\"invoices_max_total,omitzero\" model:\"max=invoices.total\"`")
}

func TestAnAggregateEntryShowsTheFieldThatItsRelationshipFills(t *testing.T) {
	probe, d := bind.NewProbe[desk]()
	bound, err := entries.New(
		entries.NewCountTextEntry(&d.Posts).Label("Posts"),
		entries.NewSumTextEntry(&d.Posts, func(p *post) *int64 { return &p.ID }),
		entries.NewExistsTextEntry(&d.Posts),
		entries.NewMaxTextEntry(&d.Posts, func(p *post) *int64 { return &p.ID }),
		entries.NewMinTextEntry(&d.Posts, func(p *post) *int64 { return &p.ID }),
	).BindInfolist(probe)
	if err != nil {
		t.Fatal(err)
	}
	for i, want := range []string{"posts_count", "posts_sum_id", "posts_exists", "posts_max_id", "posts_min_id"} {
		entry := bound.Entries[i]
		if entry.Name != want || entry.Aggregate == nil || entry.Aggregate.Relation.Name != "posts" {
			t.Errorf("entry %d is %+v", i, entry)
		}
	}

	probe, d = bind.NewProbe[desk]()
	_, err = form.New(entries.NewCountTextEntry(&d.Posts)).BindForm(probe)
	wantProblem(t, err, "the posts_count entry aggregates related records, which the View page loads with its record")
	probe, d = bind.NewProbe[desk]()
	_, err = form.New(entries.NewRelationshipTextEntry(&d.Posts, func(p *post) *string { return &p.Title })).BindForm(probe)
	wantProblem(t, err, "the posts entry shows related records, which the View page loads with its record")
	probe, d = bind.NewProbe[desk]()
	_, err = entries.New(entries.NewAvgTextEntry(&d.Posts, func(p *post) *string { return &p.Title })).BindInfolist(probe)
	wantProblem(t, err, "desk has no field for the avg of its posts")
	probe, d = bind.NewProbe[desk]()
	_, err = entries.New(entries.NewSumTextEntry(&d.Posts, func(c *comment) *int64 { return &c.ID })).BindInfolist(probe)
	wantProblem(t, err, "the posts relationship's column: the function names a column of entries_test.comment, but the relationship's records are entries_test.post")
}

func TestALayoutShownByTheRecordHidesItsEntriesOnTheOthers(t *testing.T) {
	bound, err := infolist(t, func(p *post) *entries.Infolist {
		return entries.New(form.NewSection("Cover").
			VisibleFunc(func(p *post) bool { return p.Cover != nil }).
			Schema(entries.NewTextEntry(&p.Title), entries.NewImageEntry(&p.Cover).Decorative().Disk("public").CheckFileExistence()))
	})
	if err != nil {
		t.Fatal(err)
	}
	cover := "covers/rust.jpg"
	for _, entry := range bound.Entries {
		if entry.VisibleOn == nil || entry.VisibleOn(&post{}) || !entry.VisibleOn(&post{Cover: &cover}) {
			t.Errorf("the %s entry shows on a post without a cover", entry.Name)
		}
	}
	var shown []bind.Adjustment
	for _, adjustment := range bound.Adjustments {
		if adjustment.VisibleOn != nil {
			shown = append(shown, adjustment)
		}
	}
	if len(shown) != 1 {
		t.Errorf("the section's adjustments are %+v", bound.Adjustments)
	}

	probe, p := bind.NewProbe[post]()
	_, err = form.New(form.NewSection("Cover").VisibleFunc(func(*post) bool { return true }).Schema(form.NewTextInput(&p.Title))).BindForm(probe)
	wantProblem(t, err, "VisibleFunc shows it by the record that the View page shows")
	_, err = infolist(t, func(p *post) *entries.Infolist {
		return entries.New(entries.NewImageEntry(&p.Cover).Decorative().CheckFileExistence())
	})
	wantProblem(t, err, "checks its images' files, which it reads from no disk")
}

func TestAnEntryThatOpensFilesRefusesWhatItCantDo(t *testing.T) {
	for problem, build := range map[string]func(p *post) *entries.Infolist{
		"lists files that it reads from no disk: call Disk": func(p *post) *entries.Infolist {
			return entries.New(entries.NewFileEntry(&p.Cover))
		},
		"the cover entry opens its files and links to a URL": func(p *post) *entries.Infolist {
			return entries.New(entries.NewFileEntry(&p.Cover).Disk("public").URLFunc(func(_ context.Context, _ *post) (string, error) { return "/posts", nil }))
		},
		"FileNames reads the pinned column": func(p *post) *entries.Infolist {
			return entries.New(entries.NewFileEntry(&p.Cover).Disk("public").FileNames(&p.Pinned))
		},
		"opens its images' files, which it reads from no disk": func(p *post) *entries.Infolist {
			return entries.New(entries.NewImageEntry(&p.Cover).Decorative().Openable())
		},
	} {
		_, err := infolist(t, build)
		wantProblem(t, err, problem)
	}
	probe, p := bind.NewProbe[post]()
	_, err := form.New(entries.NewFileEntry(&p.Cover).Disk("public")).BindForm(probe)
	wantProblem(t, err, "the cover entry shows files on the View page: put it in the resource's Infolist")
}

func TestACustomEntrysPropsReadACatalogsLabelsInEachRequest(t *testing.T) {
	catalog := langtest.Words{"Tags": "Thẻ", ":count tags": ":count thẻ"}
	shown := bound(t, func(p *post) *entries.Infolist {
		return entries.New(
			entries.NewCustomEntry(&p.Title, "TagsList").Label("Tags").
				Props(map[string]any{"heading": i18n.LabelOf("Tags"), "count": i18n.LabelOf(":count tags")}),
		)
	})
	for locale, want := range map[string]string{"en": "Tags", "vi": "Thẻ"} {
		adjusted, err := bind.Adjust(catalog.In(t, locale), shown.Adjustments, schema.Form{Columns: shown.Schema.Columns, Components: shown.Schema.Components})
		if err != nil {
			t.Fatal(err)
		}
		var label string
		var props map[string]string
		if err := json.Unmarshal(adjusted.Components[0].Props["label"], &label); err != nil {
			t.Fatal(err)
		}
		if err := json.Unmarshal(adjusted.Components[0].Props["props"], &props); err != nil {
			t.Fatal(err)
		}
		if label != want || props["heading"] != want || props["count"] != ":count "+strings.ToLower(want) {
			t.Errorf("the entry in %s is labelled %q with the props %v", locale, label, props)
		}
	}
}

// A gallery keeps its photos in a plugin's rows, which no column holds.
type gallery struct {
	ID     int64    `json:"id"`
	Title  string   `json:"title"`
	Photos []string `json:"photos" db:"-"`
}

func TestAComputedCustomEntryShowsWhatItsFunctionReturns(t *testing.T) {
	shown := bound(t, func(*post) *entries.Infolist {
		return entries.New(entries.NewComputedCustomEntry("address", "PostLink", func(_ context.Context, p *post) []string { return []string{"blog", p.Slug} }).Props(map[string]int{"max": 5}))
	})
	encoded, err := json.Marshal(shown.Schema.Components[0])
	if err != nil {
		t.Fatal(err)
	}
	var component map[string]any
	if err := json.Unmarshal(encoded, &component); err != nil {
		t.Fatal(err)
	}
	if component["component"] != "PostLink" || component["custom"] != "entry" || component["name"] != "address" {
		t.Errorf("the entry is %s", encoded)
	}
	address, err := shown.Entries[0].State(t.Context(), &post{Slug: "rust"}, schema.ResourceRecord{})
	if got, ok := address.([]string); err != nil || !ok || !slices.Equal(got, []string{"blog", "rust"}) {
		t.Errorf("the entry shows %v: %v", address, err)
	}

	_, err = infolist(t, func(*post) *entries.Infolist {
		return entries.New(entries.NewComputedCustomEntry("address", "PostLink", func(context.Context, *gallery) string { return "" }))
	})
	wantProblem(t, err, "write its function over *post")
}

func TestACustomEntryOfARelatedValueShowsWhatTheFieldLoads(t *testing.T) {
	probe, g := bind.NewProbe[gallery]()
	shown, err := entries.New(entries.NewRelatedCustomEntry(&g.Photos, "PhotoStrip")).BindInfolist(probe)
	if err != nil {
		t.Fatal(err)
	}
	encoded, err := json.Marshal(shown.Schema.Components[0])
	if err != nil {
		t.Fatal(err)
	}
	var component map[string]any
	if err := json.Unmarshal(encoded, &component); err != nil {
		t.Fatal(err)
	}
	if component["component"] != "PhotoStrip" || component["custom"] != "entry" || component["name"] != "photos" {
		t.Errorf("the entry is %s", encoded)
	}
	photos, err := shown.Entries[0].State(context.Background(), &gallery{}, schema.ResourceRecord{"photos": jsontext.Value(`["harbour.png"]`)})
	if err != nil || string(photos.(jsontext.Value)) != `["harbour.png"]` {
		t.Errorf("the entry shows %v: %v", photos, err)
	}

	probe, g = bind.NewProbe[gallery]()
	_, err = entries.New(entries.NewRelatedCustomEntry(&g.Title, "PhotoStrip")).BindInfolist(probe)
	wantProblem(t, err, "is a column: give it a field of its own that no column holds")
}

type photo struct {
	UUID string  `json:"uuid"`
	Name string  `json:"name"`
	URL  *string `json:"url"`
}

func (p photo) NamedImage(context.Context) schema.NamedImage {
	return schema.NamedImage{Name: p.Name, URL: p.URL}
}

type album struct {
	ID     int64   `json:"id"`
	Photos []photo `json:"photos" db:"-"`
}

func TestAnImageEntryOfARelatedValueShowsItsImagesByTheirNames(t *testing.T) {
	probe, a := bind.NewProbe[album]()
	shown, err := entries.New(entries.NewRelatedImageEntry(&a.Photos)).BindInfolist(probe)
	if err != nil {
		t.Fatal(err)
	}
	loaded := jsontext.Value(`[{"uuid":"a1","name":"Harbour","url":"/harbour.png"},{"uuid":"a2","name":"plan.pdf","url":null}]`)
	photos, err := shown.Entries[0].State(t.Context(), &album{}, schema.ResourceRecord{"photos": loaded})
	if err != nil {
		t.Fatal(err)
	}
	encoded, err := json.Marshal(photos)
	if want := `[{"name":"Harbour","url":"/harbour.png"},{"name":"plan.pdf"}]`; err != nil || string(encoded) != want {
		t.Errorf("the entry shows %s: %v, want %s", encoded, err, want)
	}

	probe, a = bind.NewProbe[album]()
	_, err = entries.New(entries.NewRelatedImageEntry(&a.Photos).Disk("local")).BindInfolist(probe)
	wantProblem(t, err, "the photos entry's images come with their own URLs")
}
