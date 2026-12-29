package panel

import (
	"slices"
	"testing"
	"time"

	health "github.com/halogenhq/halogen-health/go"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// The module's own tests cover the checks' cards and its summary.
func TestTheAdminsSeeTheLastMorningsAndRunTheChecks(t *testing.T) {
	client := tests.New(t)
	admin := tests.As(t, client, models.RoleAdmin)

	page := admin.Get("/admin/forge/health").AssertOK().
		AssertProp("table.records.total", float64(3)).
		AssertProp("table.records.data.0.status", "passed").
		AssertProp("table.records.data.1.status", "warning").
		AssertProp("table.records.data.1.problems", "Disk space used")
	if last := page.Prop[time.Time]("table.records.data.0.finished_at"); last.After(time.Now()) {
		t.Errorf("the last run ends at %v, which is to come", last)
	}
	var labels []string
	for _, stat := range halogentest.StatsOverviewData[health.HealthChecks[models.User]](t, page).Stats {
		labels = append(labels, stat.Label)
	}
	if !slices.Equal(labels, []string{"Database", "Cache", "Disk space used"}) {
		t.Errorf("the checks are %v", labels)
	}

	halogentest.CallResourceAction(admin, "/admin/forge/health", "run-health-checks", nil)
	admin.Get("/admin/forge/health").AssertOK().AssertProp("table.records.total", float64(4))
}
