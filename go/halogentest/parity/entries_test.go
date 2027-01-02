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
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, conformance.Declarations{
		"v1/text-entry.json":               textEntry,
		"v1/icon-entry.json":               iconEntry,
		"v1/image-entry.json":              imageEntry,
		"v1/file-entry.json":               fileEntry,
		"v1/openable-images.json":          openableImages,
		"v1/key-value-entry.json":          keyValueEntry,
		"v1/progress-entry.json":           progressEntry,
		"v1/sparkline-entry.json":          sparklineEntry,
		"v1/repeatable-entry.json":         repeatableEntry,
		"v1/infolist-layouts.json":         infolistLayouts,
		"v1/entry-presentation.json":       entryPresentation,
		"v1/infolist-section-actions.json": infolistSectionActions,
	})
}

// Beside the forms' post, it has the media, the sources and the credits.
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
	Photos       []schema.NamedImage        `json:"photos" db:"-"`
	Sources      db.JSON[map[string]string] `json:"sources"`
	Links        db.JSON[[][2]string]       `json:"links"`
	Credits      db.JSON[[]credit]          `json:"credits"`
	AccentColor  *string                    `json:"accent_color"`
	SchemaMarkup db.JSON[map[string]any]    `json:"schema_markup"`
	AuthorID     int64                      `json:"author_id"`
	Author       *staff                     `json:"author,omitzero" model:"belongs_to"`
}

type event struct {
	ID     int64  `json:"id"`
	Name   string `json:"name"`
	Agenda []talk `json:"agenda,omitzero" model:"has_many"`
}

type talk struct {
	ID       int64  `json:"id"`
	MeetupID int64  `json:"meetup_id"`
	Title    string `json:"title"`
	Speaker  string `json:"speaker"`
}

func infolistOf[M any](t testing.TB, build func(p *M) *entries.Infolist) schema.Infolist {
	t.Helper()
	probe, p := bind.NewProbe[M]()
	bound, err := build(p).BindInfolist(probe)
	if err != nil {
		t.Fatal(err)
	}

	return bound.Schema
}

func infolistSectionActions(t testing.TB) []conformance.Parts {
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
		// The section's header alone, which the corpus holds as a request answers it.
		if len(adjustment.Header) == 0 {
			continue
		}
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

	return []conformance.Parts{
		{Infolist: new(schema.Infolist{Columns: shown.Columns, Components: shown.Components})},
	}
}

func textEntry(t testing.TB) []conformance.Parts {
	linked := conformance.Parts{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
		return entries.New(
			entries.NewTextEntry(&s.Title).
				Copyable().
				URLFunc(func(_ context.Context, s *article) (string, error) { return "/blog/" + s.Slug, nil }).
				OpenURLInNewTab(),
			entries.NewTextEntry(&s.Status).
				Badge().
				Colors(table.ValueColor("draft", schema.ColorGray), table.ValueColor("published", schema.ColorSuccess)).
				Icons(table.ValueIcon("published", "check")).
				Labels(table.ValueLabel("published", "Live")),
			entries.NewTextEntry(&s.Excerpt).
				Limit(80).
				LineClamp(2).
				HelperText("The first lines.").
				Tooltip("As feeds show it"),
			entries.NewTextEntry(&s.Keywords).Placeholder("None").InlineLabel(),
			entries.NewTextEntry(&s.Slug).Icon("link").Color(schema.ColorPrimary).HiddenLabel(),
		)
	}))}

	return []conformance.Parts{
		linked,
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&s.PublishedAt).DateTime(),
				entries.NewTextEntry(&s.EmbargoOn).Date(),
				entries.NewTextEntry(&s.CreatedAt).Since(),
				entries.NewTextEntry(&s.UpdatedAt).Time(),
				entries.NewTextEntry(&s.ReadingTime).Numeric(0).Suffix(" min").Alignment(schema.AlignmentEnd),
				entries.NewTextEntry(&s.Fee).Money("USD"),
				entries.NewTextEntry(&s.ID).Prefix("#"),
			)
		}))},
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&s.Tags).List(),
				entries.NewTextEntry(&s.Channels).Bulleted(),
				entries.NewTextEntry(&s.Gallery).List().LimitList(1),
			)
		}))},
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&s.Author.Name).Label("Author").Avatar(),
				entries.NewComputedTextEntry("words", func(_ context.Context, s *article) any { return 1200 }).Numeric(0),
			)
		}))},
	}
}

func iconEntry(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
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
		}))},
	}
}

func progressEntry(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Infolist: new(infolistOf(t, func(p *post) *entries.Infolist {
			return entries.New(
				entries.NewProgressEntry(&p.Position).Label("Checklist").Max(&p.ReadingTime),
				entries.NewProgressEntry(&p.ReadingTime).MaxValue(20).Color(schema.ColorInfo).Thresholds(table.ProgressThreshold(100, schema.ColorGray)),
				entries.NewProgressEntry(&p.Fee).MaxFunc(func(*post) float64 { return 2000 }),
			)
		}))},
	}
}

func sparklineEntry(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Infolist: new(infolistOf(t, func(p *post) *entries.Infolist {
			return entries.New(
				entries.NewSparklineEntry(&p.Comments, func(c *comment) *time.Time { return &c.CreatedAt }).Per(schema.IntervalWeek).Last(4).Label("Comments per week"),
				entries.NewLoadedSparklineEntry("views", func(p *post) int64 { return p.ID }, dailyViews).
					Color(schema.ColorInfo).Placeholder("Not measured"),
			)
		}))},
	}
}

func imageEntry(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(
				entries.NewImageEntry(&s.Cover).Alt("The post's cover").Size(160),
				entries.NewImageEntry(&s.Gallery).Decorative().Circular().Stacked().Limit(2),
			)
		}))},
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(entries.NewRelatedImageEntry(&s.Photos).Size(40).Square().Wrap())
		}))},
	}
}

func fileEntry(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(
				entries.NewFileEntry(&s.Gallery).Disk("local").Label("Slides"),
				entries.NewFileEntry(&s.Cover).Disk("local").Label("Poster").Placeholder("No poster"),
			)
		}))},
	}
}

func openableImages(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(entries.NewImageEntry(&s.Gallery).Disk("local").Alt("The meetup").Openable().Label("Photos"))
		}))},
		{Resource: new(tableOf(t, func(p *article) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewImageColumn(&p.Cover).Disk("local").Alt("The post's cover").Openable(),
			)
		}))},
	}
}

func keyValueEntry(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(entries.NewKeyValueEntry(&s.Sources).KeyLabel("Outlet").ValueLabel("Link"))
		}))},
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(entries.NewKeyValueEntry(&s.Links))
		}))},
	}
}

func repeatableEntry(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Infolist: new(infolistOf(t, func(m *event) *entries.Infolist {
			return entries.New(
				entries.NewRelationshipRepeatableEntry(&m.Agenda).
					Label("Agenda").
					Grid(2).
					Columns(2).
					Schema(func(t *talk) []form.Component {
						return []form.Component{entries.NewTextEntry(&t.Title), entries.NewTextEntry(&t.Speaker)}
					}),
			)
		}))},
	}
}

func infolistLayouts(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(
				form.NewSection("Details").Schema(entries.NewTextEntry(&s.Title)),
				form.NewSection("Activity").
					Lazy().
					Schema(entries.NewComputedTextEntry("comments", func(context.Context, *article) any { return 3 }).Label("Comments")),
				form.NewFieldset("Money").Schema(entries.NewTextEntry(&s.Fee).Money("USD")),
				form.NewGrid().Columns(2).Schema(entries.NewTextEntry(&s.Slug), entries.NewTextEntry(&s.Status)),
				form.NewGroup().Schema(entries.NewTextEntry(&s.Keywords)),
				form.NewTabs().Tab(form.NewTab("Search").Schema(entries.NewTextEntry(&s.Excerpt))),
			)
		}))},
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(
				form.NewSection("Publishing").Columns(3).Schema(
					entries.NewTextEntry(&s.Slug),
					entries.NewTextEntry(&s.Status),
					entries.NewTextEntry(&s.Keywords),
				),
				form.NewTabs().Tab(form.NewTab("Search").
					Columns(2).
					Schema(entries.NewTextEntry(&s.Title), entries.NewTextEntry(&s.Excerpt))),
			)
		}))},
	}
}

func entryPresentation(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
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
		}))},
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(
				entries.NewColorEntry(&s.AccentColor).Copyable(),
				entries.NewCodeEntry(&s.SchemaMarkup).Language(schema.LanguageJSON),
			)
		}))},
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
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
		}))},
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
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
		}))},
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(
				entries.NewRepeatableEntry(&s.Credits).
					Schema(func(c *credit) []form.Component {
						return []form.Component{entries.NewTextEntry(&c.Name), entries.NewTextEntry(&c.Role)}
					}).
					Table(entries.NewTableColumn("Name").Width("12rem"), entries.NewTableColumn("Role").Alignment(schema.AlignmentEnd)).
					WithoutContainer(),
			)
		}))},
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&s.Status).
					Badge().
					Colors(table.ValueColor("draft", schema.ColorGray)).
					ColorFunc(func(*article) schema.Color { return schema.ColorDanger }).
					IconFunc(func(*article) schema.Icon { return "clock" }).
					TooltipFunc(func(context.Context, *article) string { return "Due yesterday" }),
				entries.NewTextEntry(&s.Fee).
					Tooltip("Before tax").
					TooltipFunc(func(context.Context, *article) string { return "" }),
				entries.NewIconEntry(&s.Featured).
					Boolean().
					ColorFunc(func(*article) schema.Color { return schema.ColorWarning }).
					IconFunc(func(*article) schema.Icon { return "pin" }),
			)
		}))},
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&s.Fee).Money("USD").DivideBy(100),
				entries.NewTextEntry(&s.ReadingTime).Compact(),
			)
		}))},
	}
}
