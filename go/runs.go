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

// RunStatus is how a run ended, which is how its worst check did.
type RunStatus string

// The statuses of a run.
const (
	RunStatusPassed  RunStatus = "passed"
	RunStatusWarning RunStatus = "warning"
	RunStatusFailed  RunStatus = "failed"
)

// HealthRun is a run of the checks, as the history keeps it.
type HealthRun struct {
	ID         int64     `json:"id"`
	FinishedAt time.Time `json:"finished_at"`
	Status     RunStatus `json:"status"`
	// Problems are the labels of the checks that warned or failed, nil when
	// every check passed.
	Problems *string `json:"problems"`
}

// HealthRuns reads the runs that the package's database store keeps, newest
// first. An application that keeps its results elsewhere has none here.
type HealthRuns[U User] struct{}

// Capabilities returns the key alone, which orders the runs as they ended.
func (HealthRuns[U]) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"id"}}
}

// Records returns the page of runs that query asks for.
func (HealthRuns[U]) Records(ctx context.Context, query halogen.SourceQuery, _ *U) (halogen.SourcePage[HealthRun], error) {
	var page halogen.SourcePage[HealthRun]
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
	page.Rows = make([]HealthRun, len(found))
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

func runOf(id int64, snapshot spatie.Snapshot) HealthRun {
	run := HealthRun{ID: id, FinishedAt: time.Unix(snapshot.FinishedAt, 0).UTC(), Status: RunStatusPassed}
	for _, check := range problems(snapshot) {
		if check.Status != spatie.Warning {
			run.Status = RunStatusFailed
		} else if run.Status == RunStatusPassed {
			run.Status = RunStatusWarning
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

func runsTable[U User]() *halogen.SourceTable[HealthRun, U] {
	return halogen.NewSourceTable(HealthRuns[U]{},
		func(r *HealthRun) *int64 { return &r.ID },
		func(r *HealthRun) *table.Table {
			return table.New(
				table.NewTextColumn(&r.FinishedAt).Label("Finished").DateTime().SinceTooltip(),
				table.NewTextColumn(&r.Status).Badge().
					Labels(
						table.ValueLabel(RunStatusPassed, "Passed"),
						table.ValueLabel(RunStatusWarning, "Warning"),
						table.ValueLabel(RunStatusFailed, "Failed"),
					).
					Colors(
						table.ValueColor(RunStatusPassed, schema.ColorSuccess),
						table.ValueColor(RunStatusWarning, schema.ColorWarning),
						table.ValueColor(RunStatusFailed, schema.ColorDanger),
					),
				table.NewTextColumn(&r.Problems).Label("Needs attention").Placeholder("Nothing"),
			).
				DefaultSort(&r.ID, table.SortDirectionDesc).
				EmptyStateHeading("No runs kept").
				EmptyStateDescription("Run the checks, or schedule health:check, to see how they change over time.").
				Paginated(10, 25, 50)
		},
	)
}
