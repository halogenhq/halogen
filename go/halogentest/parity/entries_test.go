package parity

import (
	"context"
	"maps"
	"reflect"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"infolists/text-entry":               textEntry,
		"infolists/icon-entry":               iconEntry,
		"infolists/image-entry":              imageEntry,
		"infolists/key-value-entry":          keyValueEntry,
		"infolists/repeatable-entry":         repeatableEntry,
		"infolists/infolist-layouts":         infolistLayouts,
		"infolists/entry-presentation":       entryPresentation,
		"infolists/infolist-section-actions": infolistSectionActions,
	})
}

// article is a post as its View page shows it, with the media, the sources
// and the credits that the forms' post leaves out.
type article struct {
	ID           int64                      `json:"id"`
	Title        string                     `json:"title"`
	Slug         string                     `json:"slug"`
	Excerpt      *string                    `json:"excerpt"`
	Content      *string                    `json:"content"`
	Status       string                     `json:"status"`
	Published    bool                       `json:"published"`
	Featured     bool                       `json:"featured"`
	PublishedAt  *time.Time                 `json:"published_at"`
	CreatedAt    time.Time                  `json:"created_at"`
	UpdatedAt    time.Time                  `json:"updated_at"`
	EmbargoOn    *date.Date                 `json:"embargo_on"`
	ReadingTime  *int32                     `json:"reading_time"`
	Fee          *float64                   `json:"fee"`
	Tags         db.JSON[[]string]          `json:"tags"`
	Channels     db.JSON[[]string]          `json:"channels"`
	Keywords     *string                    `json:"keywords"`
	Cover        *string                    `json:"cover"`
	Gallery      db.JSON[[]string]          `json:"gallery"`
	Sources      db.JSON[map[string]string] `json:"sources"`
	Credits      db.JSON[[]credit]          `json:"credits"`
	AccentColor  *string                    `json:"accent_color"`
	SchemaMarkup db.JSON[map[string]any]    `json:"schema_markup"`
	AuthorID     int64                      `json:"author_id"`
	Author       *staff                     `json:"author,omitzero" model:"belongs_to"`
}

// event is a meetup of the community, with the talks of its agenda.
type event struct {
	ID     int64  `json:"id"`
	Name   string `json:"name"`
	Agenda []talk `json:"agenda,omitzero" model:"has_many"`
}

// talk is a talk of a meetup's agenda.
type talk struct {
	ID       int64  `json:"id"`
	MeetupID int64  `json:"meetup_id"`
	Title    string `json:"title"`
	Speaker  string `json:"speaker"`
}

// infolistOf binds the infolist that build declares over a probe of M.
func infolistOf[M any](t testing.TB, build func(p *M) *entries.Infolist) schema.Infolist {
	t.Helper()
	probe, p := bind.NewProbe[M]()
	bound, err := build(p).BindInfolist(probe)
	if err != nil {
		t.Fatal(err)
	}

	return bound.Schema
}

// infolistCase is a case of an infolist's corpus file: the infolist on the
// View page of record, and what the page shows.
func infolistCase(name string, infolist schema.Infolist, record map[string]any, expect ...any) map[string]any {
	return map[string]any{"name": name, "infolist": infolist, "record": record, "expect": expect}
}

// infolistSectionActions binds a section's header actions as the View page
// shows them on a record: the resource's Feature, which every user may run
// on it, and a URL action with the URL that it opens.
func infolistSectionActions(t testing.TB) []any {
	probe, p := bind.NewProbe[post]()
	bound, err := entries.New(form.NewSection("Publishing").
		HeaderActions(
			entries.HeaderAction[Feature](),
			entries.HeaderURLAction(action.NewURLAction[post]("View on the blog").
				URLFunc(func(context.Context, *post) (string, error) { return "https://forge.example/rust", nil }).
				OpenURLInNewTab()),
		).
		Schema(entries.NewTextEntry(&p.Title))).BindInfolist(probe)
	if err != nil {
		t.Fatal(err)
	}
	target := bind.ActionTarget{Probe: probe, Model: reflect.TypeFor[post](), User: reflect.TypeFor[staff]()}
	feature, err := action.NewRecordAction(Feature{}).BindAction(target)
	if err != nil {
		t.Fatal(err)
	}
	var adjustments []bind.Adjustment
	for _, adjustment := range bound.Adjustments {
		var header []schema.SectionHeaderAction
		for _, item := range adjustment.Header {
			if item.Named != reflect.TypeFor[Feature]() && item.URL == nil {
				t.Fatalf("the section shows the %s action, which the case offers none of", item.Named)
			}
			if item.URL == nil {
				header = append(header, schema.SectionHeaderAction{Record: &schema.EntryAction{Action: feature.Action.Schema, State: &schema.RecordActionState{}}})
				continue
			}
			location, err := item.URL.URL(t.Context(), &post{Slug: "rust"})
			if err != nil {
				t.Fatal(err)
			}
			header = append(header, schema.SectionHeaderAction{Record: &schema.EntryAction{Action: item.URL.Schema, State: &schema.RecordActionState{URL: &location}}})
		}
		adjustments = append(adjustments, bind.Adjustment{Path: adjustment.Path, Props: func(context.Context) (map[string]any, error) {
			return map[string]any{"headerActions": header}, nil
		}})
	}
	shown, err := bind.Adjust(t.Context(), adjustments, schema.Form{Columns: bound.Schema.Columns, Components: bound.Schema.Components})
	if err != nil {
		t.Fatal(err)
	}

	return []any{infolistCase("a record action and a URL action in a section's header",
		schema.Infolist{Columns: shown.Columns, Components: shown.Components},
		map[string]any{"title": "Rust in production"},
		role("heading", "Publishing"), text("Rust in production"),
	)}
}

// items is the states of a repeatable entry's items, each its values.
func items(values ...map[string]any) []any {
	shown := make([]any, 0, len(values))
	for _, value := range values {
		shown = append(shown, map[string]any{"values": value, "urls": map[string]any{}})
	}

	return shown
}

func textEntry(t testing.TB) []any {
	linked := infolistCase("text, a badge with colors and labels, a link and a copy button",
		infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&s.Title).
					Copyable().
					URLFunc(func(s *article) string { return "/blog/" + s.Slug }).
					OpenURLInNewTab(),
				entries.NewTextEntry(&s.Status).
					Badge().
					Colors(table.ValueColor("draft", schema.ColorGray), table.ValueColor("published", schema.ColorSuccess)).
					Labels(table.ValueLabel("published", "Live")),
				entries.NewTextEntry(&s.Excerpt).
					Limit(80).
					LineClamp(2).
					HelperText("The first lines.").
					Tooltip("As feeds show it"),
				entries.NewTextEntry(&s.Keywords).Placeholder("None").InlineLabel(),
				entries.NewTextEntry(&s.Slug).Icon("link").Color(schema.ColorPrimary).HiddenLabel(),
			)
		}),
		map[string]any{
			"title":    "Rust in production",
			"status":   "published",
			"excerpt":  "What a year of Rust services taught us.",
			"keywords": nil,
			"slug":     "rust-in-production",
		},
		role("link", "Rust in production"),
		map[string]any{"role": "button", "name": map[string]any{"message": "table.copy", "replace": map[string]any{"label": "Title"}}},
		text("Live"), text("The first lines."), text("None"), text("rust-in-production"),
	)
	linked["props"] = map[string]any{"entryUrls": map[string]any{"title": "/blog/rust-in-production"}}

	return []any{
		linked,
		infolistCase("dates, numbers and money, with a prefix, a suffix and an alignment",
			infolistOf(t, func(s *article) *entries.Infolist {
				return entries.New(
					entries.NewTextEntry(&s.PublishedAt).DateTime(),
					entries.NewTextEntry(&s.EmbargoOn).Date(),
					entries.NewTextEntry(&s.CreatedAt).Since(),
					entries.NewTextEntry(&s.UpdatedAt).Time(),
					entries.NewTextEntry(&s.ReadingTime).Numeric(0).Suffix(" min").Alignment(schema.AlignmentEnd),
					entries.NewTextEntry(&s.Fee).Money("USD"),
					entries.NewTextEntry(&s.ID).Prefix("#"),
				)
			}),
			map[string]any{
				"published_at": "2026-11-02T09:30:00Z",
				"embargo_on":   "2026-11-01",
				"created_at":   "2026-10-30T12:00:00Z",
				"updated_at":   "2026-11-03T16:45:00Z",
				"reading_time": 7,
				"fee":          1250.5,
				"id":           1,
			},
			text("Published at"), text("Embargo on"), text("$1,250.50"), text("#1"),
		),
		infolistCase("a list, a bulleted list and a list cut short",
			infolistOf(t, func(s *article) *entries.Infolist {
				return entries.New(
					entries.NewTextEntry(&s.Tags).List(),
					entries.NewTextEntry(&s.Channels).Bulleted(),
					entries.NewTextEntry(&s.Gallery).List().LimitList(1),
				)
			}),
			map[string]any{
				"tags":     []any{"rust", "ops"},
				"channels": []any{"web", "newsletter"},
				"gallery":  []any{"/storage/a.jpg", "/storage/b.jpg"},
			},
			text("rust"), text("ops"), text("web"), text("newsletter"),
		),
		infolistCase("a related record's attribute and a computed state",
			infolistOf(t, func(s *article) *entries.Infolist {
				return entries.New(
					entries.NewRelationshipTextEntry(&s.Author, "name").Label("Author"),
					entries.NewComputedTextEntry("words", func(s *article) any { return 1200 }).Numeric(0),
				)
			}),
			map[string]any{"author__name": "Ada Lovelace", "words": 1200},
			text("Author"), text("Ada Lovelace"), text("Words"),
		),
	}
}

func iconEntry(t testing.TB) []any {
	return []any{
		infolistCase("a yes or no icon, and icons and colors by value",
			infolistOf(t, func(s *article) *entries.Infolist {
				return entries.New(
					entries.NewIconEntry(&s.Published).Boolean(),
					entries.NewIconEntry(&s.Featured).
						TrueIcon("star").
						FalseIcon("star-off").
						TrueColor(schema.ColorWarning).
						FalseColor(schema.ColorGray),
					entries.NewIconEntry(&s.Status).
						Icons(table.ValueIcon("draft", "pencil"), table.ValueIcon("published", "check")).
						Colors(table.ValueColor("published", schema.ColorSuccess)),
				)
			}),
			map[string]any{"published": true, "featured": false, "status": "published"},
			text("Published"), text("Featured"), text("Status"),
		),
	}
}

func imageEntry(t testing.TB) []any {
	return []any{
		infolistCase("an image with its text alternative, and stacked decorative images",
			infolistOf(t, func(s *article) *entries.Infolist {
				return entries.New(
					entries.NewImageEntry(&s.Cover).Alt("The post's cover").Size(160),
					entries.NewImageEntry(&s.Gallery).Decorative().Circular().Stacked().Limit(2),
				)
			}),
			map[string]any{
				"cover":   "/storage/covers/rust.jpg",
				"gallery": []any{"/storage/a.jpg", "/storage/b.jpg", "/storage/c.jpg"},
			},
			role("img", "The post's cover"), text("Gallery"),
		),
	}
}

func keyValueEntry(t testing.TB) []any {
	return []any{
		infolistCase("pairs with their labels",
			infolistOf(t, func(s *article) *entries.Infolist {
				return entries.New(entries.NewKeyValueEntry(&s.Sources).KeyLabel("Outlet").ValueLabel("Link"))
			}),
			map[string]any{"sources": map[string]any{"Rust blog": "https://blog.rust-lang.org"}},
			text("Outlet"), text("Link"), text("Rust blog"), text("https://blog.rust-lang.org"),
		),
	}
}

func repeatableEntry(t testing.TB) []any {
	return []any{
		infolistCase("a meetup's talks, each in a grid",
			infolistOf(t, func(m *event) *entries.Infolist {
				return entries.New(
					entries.NewRelationshipRepeatableEntry(&m.Agenda).
						Label("Agenda").
						Grid(2).
						Columns(2).
						Schema(func(t *talk) []form.Component {
							return []form.Component{entries.NewTextEntry(&t.Title), entries.NewTextEntry(&t.Speaker)}
						}),
				)
			}),
			map[string]any{"agenda": items(
				map[string]any{"title": "Rust in production", "speaker": "Ada Lovelace"},
				map[string]any{"title": "Async traits", "speaker": "Grace Hopper"},
			)},
			text("Agenda"), text("Rust in production"), text("Grace Hopper"),
		),
	}
}

func infolistLayouts(t testing.TB) []any {
	return []any{
		infolistCase("entries in sections, a lazy section, a fieldset, a grid, a group and tabs",
			infolistOf(t, func(s *article) *entries.Infolist {
				return entries.New(
					form.NewSection("Details").Schema(entries.NewTextEntry(&s.Title)),
					form.NewSection("Activity").
						Lazy().
						Schema(entries.NewComputedTextEntry("comments", func(*article) any { return 3 }).Label("Comments")),
					form.NewFieldset("Money").Schema(entries.NewTextEntry(&s.Fee).Money("USD")),
					form.NewGrid().Columns(2).Schema(entries.NewTextEntry(&s.Slug), entries.NewTextEntry(&s.Status)),
					form.NewGroup().Schema(entries.NewTextEntry(&s.Keywords)),
					form.NewTabs().Tab(form.NewTab("Search").Schema(entries.NewTextEntry(&s.Excerpt))),
				)
			}),
			map[string]any{
				"title":    "Rust in production",
				"fee":      1250.5,
				"slug":     "rust-in-production",
				"status":   "published",
				"keywords": "rust",
				"excerpt":  "A year of Rust.",
			},
			role("heading", "Details"), role("heading", "Activity"), role("group", "Money"), role("tab", "Search"), text("Rust in production"),
		),
	}
}

func entryPresentation(t testing.TB) []any {
	return []any{
		infolistCase("rendered rich text, a headline, a monospace slug with an icon after it, a cut excerpt, split keywords, an expandable list and dates in a zone",
			infolistOf(t, func(s *article) *entries.Infolist {
				return entries.New(
					entries.NewTextEntry(&s.Content).HTML().ColumnSpanFull(),
					entries.NewTextEntry(&s.Title).Size(schema.TextSizeLG).Weight(schema.FontWeightSemibold),
					entries.NewTextEntry(&s.Slug).
						FontFamily(schema.FontFamilyMono).
						Icon("link").
						IconColor(schema.ColorPrimary).
						IconPosition(schema.IconPositionAfter).
						WithoutWrap(),
					entries.NewTextEntry(&s.Excerpt).Words(4),
					entries.NewTextEntry(&s.Keywords).Separator(",").Badge(),
					entries.NewTextEntry(&s.Tags).Badge().LimitList(1).ExpandableLimitedList(),
					entries.NewTextEntry(&s.PublishedAt).Since().DateTimeTooltip().Timezone("Asia/Ho_Chi_Minh"),
					entries.NewTextEntry(&s.CreatedAt).DateTime().DateStyle(schema.DateStyleLong).TimeStyle(schema.DateStyleShort),
				)
			}),
			map[string]any{
				"content":      "<p>A <strong>year</strong> of Rust services.</p>",
				"title":        "Rust in production",
				"slug":         "rust-in-production",
				"excerpt":      "What a year of Rust services taught us.",
				"keywords":     "rust,ops",
				"tags":         []any{"rust", "ops", "async"},
				"published_at": "2026-11-02T09:30:00Z",
				"created_at":   "2026-10-30T12:00:00Z",
			},
			text("year"), text("Rust in production"), text("rust-in-production"), text("ops"), text("Published at"),
		),
		infolistCase("a color with its copy button, and code",
			infolistOf(t, func(s *article) *entries.Infolist {
				return entries.New(
					entries.NewColorEntry(&s.AccentColor).Copyable(),
					entries.NewCodeEntry(&s.SchemaMarkup).Language(schema.LanguageJSON),
				)
			}),
			map[string]any{
				"accent_color":  "#2563eb",
				"schema_markup": map[string]any{"@type": "Article", "headline": "Rust in production"},
			},
			text("#2563eb"),
			map[string]any{"role": "button", "name": map[string]any{"message": "table.copy", "replace": map[string]any{"label": "Accent color"}}},
			text("Schema markup"),
		),
		infolistCase("icons named by their values' labels, beside them or alone",
			infolistOf(t, func(s *article) *entries.Infolist {
				return entries.New(
					entries.NewIconEntry(&s.Status).
						Icons(table.ValueIcon("draft", "pencil"), table.ValueIcon("published", "check")).
						Labels(table.ValueLabel("draft", "Draft"), table.ValueLabel("published", "Published")).
						Size(schema.IconSizeMD),
					entries.NewIconEntry(&s.Featured).
						Boolean().
						Labels(table.ValueLabel(true, "Featured"), table.ValueLabel(false, "Not featured")).
						IconOnly(),
				)
			}),
			map[string]any{"status": "published", "featured": true},
			text("Published"), role("img", "Featured"),
		),
		infolistCase("square images, stacked with a ring and an overlap, that wrap",
			infolistOf(t, func(s *article) *entries.Infolist {
				return entries.New(
					entries.NewImageEntry(&s.Gallery).
						Decorative().
						Square().
						Size(64).
						ImageWidth(64).
						Stacked().
						Ring(4).
						Overlap(12).
						Wrap(),
				)
			}),
			map[string]any{"gallery": []any{"/storage/a.jpg", "/storage/b.jpg", "/storage/c.jpg"}},
			text("Gallery"),
		),
		infolistCase("a list column's items as the rows of a table, without a container",
			infolistOf(t, func(s *article) *entries.Infolist {
				return entries.New(
					entries.NewRepeatableEntry(&s.Credits).
						Schema(func(c *credit) []form.Component {
							return []form.Component{entries.NewTextEntry(&c.Name), entries.NewTextEntry(&c.Role)}
						}).
						Table(entries.NewTableColumn("Name").Width("12rem"), entries.NewTableColumn("Role").Alignment(schema.AlignmentEnd)).
						WithoutContainer(),
				)
			}),
			map[string]any{"credits": items(
				map[string]any{"name": "Ada Lovelace", "role": "Editing"},
				map[string]any{"name": "Grace Hopper", "role": "Photography"},
			)},
			role("columnheader", "Name"), role("columnheader", "Role"), text("Ada Lovelace"), text("Photography"),
		),
	}
}
