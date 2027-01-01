// Package widgets holds the sales dashboard's period and the widget that
// covers it, of the page "Dashboards" (docs/widgets/dashboards.md).
package widgets

//#region widgets/dashboards/period-filters
import (
	"context"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/i18n"
)

// Period is the days up to today that the dashboard covers.
type Period string

const (
	PeriodWeek    Period = "week"
	PeriodMonth   Period = "month"
	PeriodQuarter Period = "quarter"
)

func (p Period) Label() string {
	switch p {
	case PeriodWeek:
		return "Last 7 days"
	case PeriodQuarter:
		return "Last 90 days"
	default:
		return "Last 30 days"
	}
}

type SalesFilters struct {
	Period *Period `json:"period"`
}

// Days returns the first and the last day of the period: the last 30 days,
// unless set.
func (f *SalesFilters) Days(ctx context.Context) (date.Date, date.Date) {
	days := 30
	if f.Period != nil {
		switch *f.Period {
		case PeriodWeek:
			days = 7
		case PeriodQuarter:
			days = 90
		}
	}
	today := date.TodayIn(ctx, i18n.Timezone(ctx))

	return today.AddDays(1 - days), today
}

//#endregion widgets/dashboards/period-filters
