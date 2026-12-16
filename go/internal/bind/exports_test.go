package bind

import (
	"context"
	"slices"
	"testing"

	"halogenhq.dev/halogen/i18n"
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
	catalog := i18n.NewCatalog("newsroom", "fee").
		Messages("en", []byte(`{"fee": "Fee"}`)).
		Messages("vi", []byte(`{"fee": "Nhuận bút"}`))
	exporter := Exporter{Columns: []ExportColumn{{Name: "fee", Label: catalog.Label("fee")}, {Name: "reading_time"}}}
	importer := Importer{Columns: []ImportColumn{{Name: "amount", Label: catalog.Label("fee"), Required: true}}}
	for locale, want := range map[string]string{"en": "Fee", "vi": "Nhuận bút"} {
		ctx := i18n.WithLocale(context.Background(), locale)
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
