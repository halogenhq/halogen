package health

import (
	"context"
	"strings"
	"time"

	spatie "github.com/spatie/laravel-health-go"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// runStatus is how a run ended, which is how its worst check did.
type runStatus string

const (
	runPassed  runStatus = "passed"
	runWarning runStatus = "warning"
	runFailed  runStatus = "failed"
)

// healthRun is a run of the checks, as the history keeps it.
type healthRun struct {
	ID         int64     `json:"id"`
	FinishedAt time.Time `json:"finished_at"`
	Status     runStatus `json:"status"`
	// Problems are the labels of the checks that warned or failed, nil when
	// every check passed.
	Problems *string `json:"problems"`
}

// healthRuns reads the runs that the package's database store keeps, newest
// first. An application that keeps its results elsewhere has none here.
type healthRuns[U User] struct{}

// Capabilities returns the key alone, which orders the runs as they ended.
func (healthRuns[U]) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"id"}}
}

// Records returns the page of runs that query asks for.
func (healthRuns[U]) Records(ctx context.Context, query halogen.SourceQuery, _ *U) (halogen.SourcePage[healthRun], error) {
	var page halogen.SourcePage[healthRun]
	total, err := model.Query[spatie.HistoryItem]().Count(ctx)
	if err != nil {
		return page, err
	}
	items := model.Query[spatie.HistoryItem]()
	if len(query.Sort) > 0 && !query.Sort[0].Descending {
		items = items.OrderBy("id")
	} else {
		items = items.OrderByDesc("id")
	}
	found, err := items.
		Offset(query.Offset()).
		Limit(query.PerPage).
		Get(ctx)
	if err != nil {
		return page, err
	}
	page.Total = new(total)
	page.Rows = make([]healthRun, len(found))
	decode := spatie.DatabaseStore("").Decode
	for i, item := range found {
		snapshot, err := decode(item)
		if err != nil {
			return page, err
		}
		page.Rows[i] = runOf(item.ID, snapshot)
	}

	return page, nil
}

func runOf(id int64, snapshot spatie.Snapshot) healthRun {
	run := healthRun{ID: id, FinishedAt: time.Unix(snapshot.FinishedAt, 0).UTC(), Status: runPassed}
	for _, check := range problems(snapshot) {
		if check.Status != spatie.Warning {
			run.Status = runFailed
		} else if run.Status == runPassed {
			run.Status = runWarning
		}
	}
	if labels := labelsOf(problems(snapshot)); labels != "" {
		run.Problems = &labels
	}

	return run
}

// The checks that warned, failed or crashed.
func problems(snapshot spatie.Snapshot) []spatie.Result {
	var found []spatie.Result
	for _, check := range snapshot.CheckResults {
		if check.Status != spatie.OK && check.Status != spatie.Skipped {
			found = append(found, check)
		}
	}

	return found
}

func labelsOf(checks []spatie.Result) string {
	labels := make([]string, len(checks))
	for i, check := range checks {
		labels[i] = check.Label
	}

	return strings.Join(labels, ", ")
}

func runsTable[U User]() *halogen.SourceTable[healthRun, U] {
	// A column's value labels are words, which the panel takes as it boots.
	status := func(key text) string { return catalog.Message(context.Background(), key) }

	return halogen.NewSourceTable(healthRuns[U]{},
		func(r *healthRun) *int64 { return &r.ID },
		func(r *healthRun) *table.Table {
			return table.New(
				table.NewTextColumn(&r.FinishedAt).Label(catalog.Label(textFinished)).DateTime().SinceTooltip(),
				table.NewTextColumn(&r.Status).Label(catalog.Label(textStatus)).Badge().
					Labels(
						table.ValueLabel(runPassed, status(textPassed)),
						table.ValueLabel(runWarning, status(textWarning)),
						table.ValueLabel(runFailed, status(textFailed)),
					).
					Colors(
						table.ValueColor(runPassed, schema.ColorSuccess),
						table.ValueColor(runWarning, schema.ColorWarning),
						table.ValueColor(runFailed, schema.ColorDanger),
					),
				table.NewTextColumn(&r.Problems).Label(catalog.Label(textProblems)).Placeholder(catalog.Label(textNoProblems)),
			).
				DefaultSort(&r.ID, table.SortDirectionDesc).
				EmptyStateHeading(catalog.Label(textNoRuns)).
				EmptyStateDescription(catalog.Label(textNoRunsDescription)).
				Paginated(10, 25, 50)
		},
	)
}
