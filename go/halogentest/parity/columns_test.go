package parity

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"testing"
	"time"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"tables/image-column":        imageColumn,
		"tables/column-presentation": columnPresentation,
	})
}

// presented is a post with what the presentation cases' columns show.
type presented struct {
	ID          int64             `json:"id"`
	Title       string            `json:"title"`
	Slug        string            `json:"slug"`
	Content     *string           `json:"content"`
	Excerpt     *string           `json:"excerpt"`
	Status      string            `json:"status"`
	Featured    bool              `json:"featured"`
	CreatedAt   time.Time         `json:"created_at"`
	PublishedAt *time.Time        `json:"published_at"`
	Tags        db.JSON[[]string] `json:"tags"`
	Keywords    *string           `json:"keywords"`
	Channels    db.JSON[[]string] `json:"channels"`
	Gallery     db.JSON[[]string] `json:"gallery"`
	AccentColor *string           `json:"accent_color"`
}

// tableCase is a case of a table's corpus file over M, as listCase is over
// the posts, whose records are what the bound table's rows make of rows.
func tableCase[M any](t testing.TB, name string, build func(m *M) *table.Table, rows func(bound bind.Table) jsontext.Value, expect ...any) map[string]any {
	t.Helper()
	probe, m := bind.NewProbe[M]()
	bound, err := build(m).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}

	return map[string]any{
		"name": name,
		"resource": schema.Resource{
			Slug:                 "posts",
			ModelLabel:           "post",
			PluralModelLabel:     "posts",
			NavigationLabel:      "Posts",
			RecordRouteKeyName:   "id",
			RecordTitleAttribute: new("title"),
			Form:                 schema.Form{Components: []schema.Component{}},
			Table:                bound.Schema,
		},
		"records": rows(bound),
		"expect":  expect,
	}
}

// featureCase is a case of a table's corpus file over the posts' features.
func featureCase(t testing.TB, name string, build func(f *feature) *table.Table, records jsontext.Value, expect ...any) map[string]any {
	return tableCase(t, name, build, func(bind.Table) jsontext.Value { return records }, expect...)
}

// rendered returns records as the bound table's rows send them, with the
// text that its columns render, such as Markdown, rendered.
func rendered(t testing.TB, records string) func(bound bind.Table) jsontext.Value {
	return func(bound bind.Table) jsontext.Value {
		var rows []schema.ResourceRecord
		if err := json.Unmarshal([]byte(records), &rows); err != nil {
			t.Fatal(err)
		}
		for _, row := range rows {
			bound.RenderRow(row)
		}
		encoded, err := json.Marshal(rows)
		if err != nil {
			t.Fatal(err)
		}

		return encoded
	}
}

func imageColumn(t testing.TB) []any {
	return []any{featureCase(t, "an image with its text alternative, and stacked decorative images",
		func(f *feature) *table.Table {
			return table.New(
				table.NewTextColumn(&f.Title),
				table.NewImageColumn(&f.Cover).Alt("Cover").Circular().ImageHeight(40),
				table.NewImageColumn(&f.Gallery).Decorative().Stacked().Limit(2),
			)
		},
		jsontext.Value(`[{"id": 1, "title": "Rust in production", "cover": "/storage/covers/rust.jpg",
			"gallery": ["/storage/a.jpg", "/storage/b.jpg", "/storage/c.jpg"]}]`),
		role("columnheader", "Cover"), role("img", "Cover"), role("columnheader", "Gallery"),
	)}
}

func columnPresentation(t testing.TB) []any {
	return []any{
		tableCase(t, "Markdown, cut words, type, a date on hover, bullets that expand, a separator, and divided and short numbers",
			func(p *presented) *table.Table {
				return table.New(
					table.NewTextColumn(&p.Title).Weight(schema.FontWeightBold).Size(schema.TextSizeLG),
					table.NewTextColumn(&p.Slug).FontFamily(schema.FontFamilyMono),
					table.NewTextColumn(&p.Content).Markdown().LineClamp(2),
					table.NewTextColumn(&p.Excerpt).Words(3),
					table.NewTextColumn(&p.CreatedAt).Since().DateTimeTooltip(),
					table.NewTextColumn(&p.PublishedAt).DateTime().DateStyle(schema.DateStyleLong).Timezone("America/New_York"),
					table.NewTextColumn(&p.Tags).Bulleted().LimitList(1).ExpandableLimitedList(),
					table.NewTextColumn(&p.Keywords).Separator(",").Badge(),
					table.NewComputedTextColumn("fee_cents", func(*presented) any { return 125_050 }).Label("Fee").Money("USD").DivideBy(100),
					table.NewComputedTextColumn("views", func(*presented) any { return 1_250_000 }).Label("Views").Compact().Locale("en-US"),
				)
			},
			rendered(t, `[{"id": 1, "title": "Rust in production", "slug": "rust-in-production",
				"content": "**Fast** builds <script>alert(1)</script>", "excerpt": "What a year of Rust services taught us.",
				"created_at": "2026-10-30T12:00:00Z", "published_at": "2026-11-02T09:30:00Z", "tags": ["rust", "ops"],
				"keywords": "rust, ops", "fee_cents": 125050, "views": 1250000}]`),
			text("Fast"), text("What a year…"), text("ops"), text("$1,250.50"), text("1.3M"), text("rust"),
		),
		tableCase(t, "a tooltip, a color, an icon and a description that each row's closures give its cells",
			func(p *presented) *table.Table {
				return table.New(
					table.NewTextColumn(&p.Title),
					table.NewTextColumn(&p.Status).Badge().
						ColorFunc(func(*presented) schema.Color { return schema.ColorDanger }).
						DescriptionFunc(func(*presented) string { return "Two seats left" }),
					table.NewIconColumn(&p.Featured).Boolean().
						IconFunc(func(p *presented) schema.Icon {
							if p.Featured {
								return schema.Icon("pin")
							}
							return ""
						}).
						TooltipFunc(func(*presented) string { return "Pinned to the front page" }),
				)
			},
			func(bound bind.Table) jsontext.Value {
				record := presented{ID: 1, Title: "Rust in production", Status: "published", Featured: true}
				attributes := schema.ResourceRecord{
					"id":       jsontext.Value(`1`),
					"title":    jsontext.Value(`"Rust in production"`),
					"status":   jsontext.Value(`"published"`),
					"featured": jsontext.Value(`true`),
				}
				encoded, err := json.Marshal([]schema.ResourceRecord{bound.Row(&record, attributes, []string{"id", "title", "status", "featured"})})
				if err != nil {
					t.Fatal(err)
				}

				return encoded
			},
			text("Two seats left"), text("published"), roleNamed("img", "values.true"),
		),
		tableCase(t, "a list of icons, square stacked images with their rings, and a color that copies",
			func(p *presented) *table.Table {
				return table.New(
					table.NewTextColumn(&p.Title),
					table.NewIconColumn(&p.Channels).
						Icons(table.ValueIcon("email", schema.Icon("mail")), table.ValueIcon("web", schema.Icon("globe"))).
						Size(schema.IconSizeLG).Wrap(),
					table.NewImageColumn(&p.Gallery).Decorative().Square().ImageWidth(32).Stacked().Ring(3).Overlap(12).Limit(2).Wrap(),
					table.NewColorColumn(&p.AccentColor).Copyable(),
				)
			},
			rendered(t, `[{"id": 1, "title": "Rust in production", "channels": ["email", "web"],
				"gallery": ["/storage/a.jpg", "/storage/b.jpg", "/storage/c.jpg"], "accent_color": "#2563eb"}]`),
			role("img", "email"), role("img", "web"), text("#2563eb"),
			map[string]any{"role": "button", "name": map[string]any{"message": "table.copy", "replace": map[string]any{"label": "Accent color"}}},
		),
	}
}
