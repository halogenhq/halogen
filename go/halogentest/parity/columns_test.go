package parity

import (
	"context"
	"maps"
	"testing"
	"time"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, conformance.Declarations{
		"v1/image-column.json":        imageColumn,
		"v1/column-presentation.json": columnPresentation,
	})
}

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

func tableOf[M any](t testing.TB, build func(m *M) *table.Table) schema.Resource {
	t.Helper()
	probe, m := bind.NewProbe[M]()
	bound, err := build(m).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}

	return schema.Resource{
		Slug:                 "posts",
		ModelLabel:           "post",
		PluralModelLabel:     "posts",
		NavigationLabel:      "Posts",
		RecordRouteKeyName:   "id",
		RecordTitleAttribute: new("title"),
		Form:                 schema.Form{Components: []schema.Component{}},
		Table:                bound.Schema,
	}
}

func featureOf(t testing.TB, build func(f *feature) *table.Table) schema.Resource {
	return tableOf(t, build)
}

func imageColumn(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(featureOf(t, func(f *feature) *table.Table {
			return table.New(
				table.NewTextColumn(&f.Title),
				table.NewImageColumn(&f.Cover).Alt("Cover").Circular().ImageHeight(40),
				table.NewImageColumn(&f.Gallery).Decorative().Stacked().Limit(2),
			)
		}))},
		{Resource: new(featureOf(t, func(f *feature) *table.Table {
			return table.New(
				table.NewTextColumn(&f.Title),
				table.NewRelatedImageColumn("photos", featurePhotos{}).Square().Limit(2),
			)
		}))},
	}
}

type featurePhotos struct{}

func (featurePhotos) Load(context.Context, []*feature) ([][]schema.NamedImage, error) {
	return nil, nil
}

func columnPresentation(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(tableOf(t, func(p *presented) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title).Weight(schema.FontWeightBold).Size(schema.TextSizeLG),
				table.NewTextColumn(&p.Slug).FontFamily(schema.FontFamilyMono),
				table.NewTextColumn(&p.Content).Markdown().LineClamp(2),
				table.NewTextColumn(&p.Excerpt).Words(3),
				table.NewTextColumn(&p.CreatedAt).Since().DateTimeTooltip(),
				table.NewTextColumn(&p.PublishedAt).DateTime().DateStyle(schema.DateStyleLong).Timezone("America/New_York"),
				table.NewTextColumn(&p.Tags).Bulleted().LimitList(1).ExpandableLimitedList(),
				table.NewTextColumn(&p.Keywords).Separator(",").Badge(),
				table.NewComputedTextColumn("fee_cents", func(context.Context, *presented) any { return 125_050 }).Label("Fee").Money("USD").DivideBy(100),
				table.NewComputedTextColumn("views", func(context.Context, *presented) any { return 1_250_000 }).Label("Views").Compact().Locale("en-US"),
			)
		}))},
		{Resource: new(tableOf(t, func(p *presented) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewTextColumn(&p.Status).Badge().
					ColorFunc(func(*presented) schema.Color { return schema.ColorDanger }).
					DescriptionFunc(func(context.Context, *presented) string { return "Two seats left" }),
				table.NewIconColumn(&p.Featured).Boolean().
					IconFunc(func(p *presented) schema.Icon {
						if p.Featured {
							return schema.Icon("pin")
						}
						return ""
					}).
					TooltipFunc(func(context.Context, *presented) string { return "Pinned to the front page" }),
			)
		}))},
		{Resource: new(tableOf(t, func(p *presented) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewIconColumn(&p.Channels).
					Icons(table.ValueIcon("email", schema.Icon("mail")), table.ValueIcon("web", schema.Icon("globe"))).
					Size(schema.IconSizeLG).Wrap(),
				table.NewImageColumn(&p.Gallery).Decorative().Square().ImageWidth(32).Stacked().Ring(3).Overlap(12).Limit(2).Wrap(),
				table.NewColorColumn(&p.AccentColor).Copyable(),
			)
		}))},
	}
}
