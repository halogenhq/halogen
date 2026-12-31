package bind

import (
	"bytes"
	"context"
	"encoding/json/jsontext"
	"errors"
	"io"
	"reflect"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/schema"
)

func TestAQueuedExportKeepsTheColumnsThatItsRequestChose(t *testing.T) {
	asked := Sheet{
		{Name: "title", Label: "Title", Selected: true},
		{Name: "fee", Label: "Fee", Selected: true},
		{Name: "excerpt", Label: "Excerpt"},
	}
	chosen, _, ok := asked.Select(nil)
	if !ok || !slices.Equal(chosen.Names(), []string{"title", "fee"}) {
		t.Fatalf("the dialog's defaults choose %v", chosen.Names())
	}
	frozen := chosen.Names()

	if kept, ok := asked.Frozen(frozen); !ok || !slices.Equal(kept.Names(), frozen) {
		t.Errorf("the same sheet keeps %v, %v", kept.Names(), ok)
	}
	// A user who no longer sees the fee gets no file whose rows hold it
	// under the header of the columns they see now.
	withoutFee := Sheet{asked[0], asked[2]}
	if kept, ok := withoutFee.Frozen(frozen); ok {
		t.Errorf("a sheet without the fee keeps %v", kept.Names())
	}
	// Defaults that changed since don't change the choice.
	defaults := Sheet{asked[0], {Name: "fee", Label: "Fee"}, {Name: "excerpt", Label: "Excerpt", Selected: true}}
	if kept, ok := defaults.Frozen(frozen); !ok || !slices.Equal(kept.Names(), frozen) {
		t.Errorf("a sheet whose defaults changed keeps %v, %v", kept.Names(), ok)
	}
	// A column moved before another writes its cells elsewhere.
	moved := Sheet{asked[1], asked[0], asked[2]}
	if kept, ok := moved.Frozen(frozen); ok {
		t.Errorf("a sheet whose columns moved keeps %v", kept.Names())
	}
}

func TestAnExportsAndAnImportsLabelsReadInTheLocaleOfTheirRequest(t *testing.T) {
	catalog := langtest.Words{"Fee": "Nhuận bút"}
	exporter := Exporter{Columns: []ExportColumn{{Name: "fee", Label: i18n.LabelOf("Fee")}, {Name: "reading_time"}}}
	importer := Importer{Columns: []ImportColumn{{Name: "amount", Label: i18n.LabelOf("Fee"), Required: true}}}
	for locale, want := range map[string]string{"en": "Fee", "vi": "Nhuận bút"} {
		ctx := catalog.In(t, locale)
		sheet := exporter.Sheet(nil, exporter.Labels(ctx), nil)
		if sheet[0].Label != want || sheet[1].Label != "Reading time" {
			t.Errorf("the headers in %s are %q and %q", locale, sheet[0].Label, sheet[1].Label)
		}
		if got := importer.Schema(importer.Labels(ctx)).Columns[0].Label; got != want {
			t.Errorf("the import in %s offers %q", locale, got)
		}
		if positions, missing := importer.Map(ctx, []string{"Title", want}, nil); len(missing) > 0 || positions["amount"] != 1 {
			t.Errorf("a file headed %q in %s maps to %v", want, locale, positions)
		}
	}
}

type newsletter struct {
	ID      int64       `json:"id"`
	Stage   string      `json:"stage"`
	Notes   string      `json:"notes"`
	Fee     *int64      `json:"fee"`
	SentAt  *time.Time  `json:"sent_at"`
	Tags    []string    `json:"tags"`
	Opens   int64       `json:"opens,omitzero"`
	Clicks  *float64    `json:"clicks,omitzero"`
	Editor  *colleague  `json:"editor,omitzero"`
	Writers []colleague `json:"writers,omitzero"`

	Price numeric.Decimal `json:"price"`
}

type colleague struct {
	Name string `json:"name"`
}

type product struct {
	Name    string         `json:"name"`
	Summary map[string]any `json:"summary"`
}

// The products' own summaries, with no fallback.
type summaries struct{}

func (summaries) GetTranslation(_ context.Context, record any, _, locale string, _ bool) (any, string, bool, error) {
	value := record.(*product).Summary[locale]

	return value, locale, value != nil, nil
}

func (summaries) IsTranslatable(any, string) bool { return true }

func (summaries) FallbackLocale(context.Context) string { return "" }

func TestATranslatableColumnWritesAColumnForEachContentLocale(t *testing.T) {
	locales := []schema.ContentLocale{{Code: "en", Label: "English"}, {Code: "vi", Label: "Vietnamese"}}
	summary := textOf("summary", schema.TextColumn{})
	summary.Label = "Summary"
	sheet := Sheet{{Name: "name", Label: "Name"}, summary}.InLocales([]string{"summary"}, locales)
	if names, want := sheet.Names(), []string{"name", "summary_en", "summary_vi"}; !slices.Equal(names, want) {
		t.Fatalf("the columns are %v, not %v", names, want)
	}
	if headers, _ := sheet.Headers(); !slices.Equal(headers, []string{"Name", "Summary (English)", "Summary (Vietnamese)"}) {
		t.Errorf("the headers are %v", headers)
	}
	if chosen, unknown, ok := sheet.Select([]string{"summary_vi"}); !ok || unknown != "" || len(chosen) != 1 {
		t.Errorf("choosing summary_vi gave %v, %q, %v", chosen.Names(), unknown, ok)
	}
	reader := sheet.Reader(WithTranslations(t.Context(), summaries{}), &Table{}, nil, time.UTC)
	for _, c := range []struct {
		record *product
		want   []ExportCell
	}{
		{&product{Name: "Linen", Summary: map[string]any{"en": "Soft linen", "vi": nil}}, []ExportCell{{"Linen", false}, {"Soft linen", false}, {"", false}}},
		{&product{Name: "Jute"}, []ExportCell{{"Jute", false}, {"", false}, {"", false}}},
	} {
		if got, err := reader.Cells(t.Context(), c.record); err != nil || !reflect.DeepEqual(got, c.want) {
			t.Errorf("the cells are %+v, %v, not %+v", got, err, c.want)
		}
	}
}

func textOf(name string, column schema.TextColumn) SheetColumn {
	column.Name = name

	return SheetColumn{Name: name, text: &column}
}

func TestAnExportsCellsHoldTheValuesOfTheirColumnsAsTheFileShowsThem(t *testing.T) {
	table := &Table{
		Model:    reflect.TypeFor[newsletter](),
		Related:  map[string]RelatedColumn{"editor__name": {Relation: "editor", Column: "name"}},
		Computed: []Computed{{Name: "shout", State: func(_ context.Context, record any) any { return strings.ToUpper(record.(*newsletter).Notes) }}},
		Render:   map[string]func(string) string{"notes": func(text string) string { return "<p>" + text + "</p>" }},
		Cells: []Cell{{Name: "stage", State: func(context.Context, any) (*schema.CellState, error) {
			t.Error("a file shows no icon")
			return nil, nil
		}}},
	}
	aggregates := []Aggregate{{Fn: "count", Field: Field{Column: "opens"}}, {Fn: "avg", Field: Field{Column: "clicks"}}}
	sheet := Sheet{
		{Name: "id"},
		textOf("stage", schema.TextColumn{TextFormat: schema.TextFormat{Labels: []schema.ValueLabel{
			{Value: jsontext.Value(`"draft"`), Label: "Draft"}, {Value: jsontext.Value(`"sent"`), Label: "Sent"},
		}}}),
		textOf("notes", schema.TextColumn{}),
		textOf("fee", schema.TextColumn{Default: jsontext.Value("0"), TextFormat: schema.TextFormat{
			Numeric: &schema.NumberFormat{DecimalPlaces: new(2), DivideBy: new(int64(100))},
		}}),
		textOf("sent_at", schema.TextColumn{TextFormat: schema.TextFormat{Format: "dateTime"}}),
		textOf("tags", schema.TextColumn{TextFormat: schema.TextFormat{Prefix: new("#")}}),
		{Name: "opens"},
		{Name: "clicks"},
		{Name: "editor__name"},
		{Name: "shout"},
		{Name: "writers__name", own: &ExportColumn{Relation: "writers", Column: "name", Separator: new("; ")}},
		{Name: "missing"},
		textOf("price", schema.TextColumn{TextFormat: schema.TextFormat{Numeric: &schema.NumberFormat{}}}),
	}
	saigon := time.FixedZone("", 7*60*60)
	reader := sheet.Reader(t.Context(), table, aggregates, saigon)
	for _, c := range []struct {
		record *newsletter
		want   []ExportCell
	}{
		{
			&newsletter{
				ID: 9007199254740993, Stage: "sent", Notes: "**Phở** \"tái\"\n", Fee: new(int64(12345)), SentAt: new(time.Date(2026, 12, 16, 20, 0, 0, 0, time.UTC)),
				Tags: []string{"go", "rust"}, Opens: 7, Clicks: new(0.5), Editor: &colleague{"Ann"}, Writers: []colleague{{"Bob"}, {"Lê"}},
				Price: numeric.MustParse("12.50"),
			},
			[]ExportCell{
				{"9007199254740993", true}, {"Sent", false}, {"**Phở** \"tái\"\n", false}, {"123.45", true}, {"2026-12-17T03:00:00+07:00", false},
				{"#go, #rust", false}, {"7", true}, {"0.5", true}, {"Ann", false}, {"**PHỞ** \"TÁI\"\n", false}, {"Bob; Lê", false}, {"", false}, {"12.50", true},
			},
		},
		{
			&newsletter{ID: 2, Stage: "pitch"},
			[]ExportCell{
				{"2", true}, {"pitch", false}, {"", false}, {"0.00", true}, {"", false},
				{"", false}, {"0", true}, {"", false}, {"", false}, {"", false}, {"", false}, {"", false}, {"0", true},
			},
		},
	} {
		if got, err := reader.Cells(t.Context(), c.record); err != nil || !reflect.DeepEqual(got, c.want) {
			t.Errorf("the cells are %+v, %v, not %+v", got, err, c.want)
		}
		if key, err := reader.Key(c.record, "id"); err != nil || key != c.want[0].Text {
			t.Errorf("the key is %s, %v, not %s", key, err, c.want[0].Text)
		}
	}
}

func TestAPartGivesBackTheCellsThatItWasWrittenFrom(t *testing.T) {
	written := [][]ExportCell{
		{{"9007199254740993", true}, {"1.50", true}, {"-0", true}, {"007", false}, {"", false}},
		{{"=1+1", false}, {"a,b\r\n\"c\"", false}, {"Phở </script> \u2028", false}, {"[]", false}, {"null", false}},
	}
	var part bytes.Buffer
	encoder := jsontext.NewEncoder(&part)
	for _, cells := range written {
		if err := WriteCells(encoder, cells); err != nil {
			t.Fatal(err)
		}
	}
	read := func(part []byte) (rows [][]ExportCell, err error) {
		decoder := jsontext.NewDecoder(bytes.NewReader(part))
		for {
			cells, err := ReadCells(decoder, 5)
			if err != nil {
				return rows, err
			}
			rows = append(rows, cells)
		}
	}
	if rows, err := read(part.Bytes()); !errors.Is(err, io.EOF) || !reflect.DeepEqual(rows, written) {
		t.Errorf("the part reads as %+v, %v", rows, err)
	}
	if rows, err := read(part.Bytes()[:part.Len()-4]); err == nil || errors.Is(err, io.EOF) || len(rows) != 1 {
		t.Errorf("a part cut short reads as %+v, %v", rows, err)
	}
}

func TestAnAmountInItsRecordsCurrencyIsFollowedByItsCode(t *testing.T) {
	table := &Table{Currencies: map[string]func(any) string{"fee": func(record any) string { return record.(*newsletter).Notes }}}
	sheet := Sheet{textOf("fee", schema.TextColumn{TextFormat: schema.TextFormat{Numeric: &schema.NumberFormat{}}})}
	reader := sheet.Reader(t.Context(), table, nil, time.UTC)
	for _, c := range []struct {
		record *newsletter
		want   ExportCell
	}{
		{&newsletter{Fee: new(int64(500)), Notes: "JPY"}, ExportCell{"500 JPY", false}},
		{&newsletter{Fee: new(int64(500))}, ExportCell{"500", true}},
		{&newsletter{Notes: "JPY"}, ExportCell{"", false}},
	} {
		if got, err := reader.Cells(t.Context(), c.record); err != nil || got[0] != c.want {
			t.Errorf("the cell is %+v, %v, not %+v", got, err, c.want)
		}
	}
}

func TestAnAmountInMinorUnitsIsDividedByItsOwnCurrencys(t *testing.T) {
	minor := func(currency *string, places *int) *schema.NumberFormat {
		return &schema.NumberFormat{MinorUnits: new(true), Currency: currency, DecimalPlaces: places}
	}
	for _, c := range []struct {
		numeric *schema.NumberFormat
		own     string
		want    string
	}{
		{minor(nil, nil), "USD", "5.00 USD"},
		{minor(nil, nil), "JPY", "500 JPY"},
		{minor(nil, nil), "KWD", "0.500 KWD"},
		{minor(nil, nil), "", "500"},
		{minor(new("EUR"), nil), "", "5.00"},
		{minor(new("EUR"), new(0)), "", "5"},
		{minor(new("EUR"), nil), "VND", "500 VND"},
	} {
		cells := cellReader{text: &schema.TextColumn{TextFormat: schema.TextFormat{Numeric: c.numeric}}}
		if got := cells.item(jsontext.Value("500"), time.UTC, ", ", c.own); got != c.want {
			t.Errorf("500 in %q shows as %q, not %q", c.own, got, c.want)
		}
	}
}
