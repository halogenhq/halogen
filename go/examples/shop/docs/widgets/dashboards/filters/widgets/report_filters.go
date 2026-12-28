// Package widgets holds the reports' filters and the widgets that read them,
// of the page "Dashboards" (docs/widgets/dashboards.md).
package widgets

//#region widgets/dashboards/4
import (
	"context"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/i18n"

	"shop/models"
)

// ReportFilters is what the reports count, from the query string, as
// filters[from]=2026-11-01.
type ReportFilters struct {
	// From is the first day: 29 days before the last, unless set.
	From *date.Date `json:"from"`
	// To is the last day: today, unless set.
	To *date.Date `json:"to"`
	// CategoryID is the category whose products the stock figures count:
	// every category, unless set.
	CategoryID *int64           `json:"category_id"`
	Category   *models.Category `json:"category,omitzero" model:"belongs_to"`
}

// Days returns the days that the filters name, or else the last 30.
func (f *ReportFilters) Days(ctx context.Context) (date.Date, date.Date) {
	to := date.TodayIn(ctx, i18n.Timezone(ctx))
	if f.To != nil {
		to = *f.To
	}
	from := to.AddDays(-29)
	if f.From != nil {
		from = *f.From
		if to.Before(from) {
			from = to
		}
	}

	return from, to
}

//#endregion widgets/dashboards/4
