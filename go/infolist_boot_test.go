package halogen_test

import (
	"strings"
	"testing"
	"time"

	"halogenhq.dev/halogen"
	infolist "halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/table"
)

type dossier struct {
	ID     int64   `json:"id"`
	Name   string  `json:"name"`
	Folios []folio `json:"folios,omitzero" model:"has_many"`
}

type folio struct {
	ID        int64     `json:"id"`
	DossierID int64     `json:"dossier_id"`
	Pages     int64     `json:"pages"`
	TakenAt   time.Time `json:"taken_at"`
}

func TestAnInfolistDrawsOneSparklineOfARelationshipByADate(t *testing.T) {
	dossiers := panels.NewResource[dossier]().
		Policy(open[dossier]()).
		Table(func(a *dossier) *table.Table { return table.New(table.NewTextColumn(&a.Name)) }).
		Infolist(func(a *dossier) *infolist.Infolist {
			return infolist.New(
				infolist.NewSparklineEntry(&a.Folios, func(f *folio) *time.Time { return &f.TakenAt }),
				infolist.NewSparklineEntry(&a.Folios, func(f *folio) *time.Time { return &f.TakenAt }).Sum(func(f *folio) *int64 { return &f.Pages }),
			)
		})
	message := boot(t, halogen.NewPanel("admin", everyone).Resources(dossiers))
	if want := "its infolist has two sparklines of folios_trend_taken_at: keep one"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}
