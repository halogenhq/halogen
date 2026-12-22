package audience

import (
	"context"
	"encoding/json/v2"
	"net/http"
	"strings"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// The newsletter's deliveries, which its provider's script reports through
// the newsroom's HTTP API on an editor's token. No desk works on them, so the
// resource has no pages: a report validates by its own rules and the
// resource's, fills the delivery, and reads back as what the script reads.
// The HTTP case api/resource-without-pages holds what both implementations answer.

// The seed's fourth issue went out, and waits for its report.
func unreported(t *testing.T, ctx context.Context) models.Issue {
	t.Helper()
	issue, err := model.Query[models.Issue]().WhereEq("number", 4).WhereEq("publication_id", tests.Forge(t, ctx).ID).First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return issue
}

func TestTheProviderReportsAnIssueAndThenItsOpens(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	issue := unreported(t, ctx)
	provider := halogentest.NewAPI(t, client, "admin", "/admin/forge/api", tests.Staff(t, ctx, models.RoleEditor)).Scopes(ai.ScopeRead, ai.ScopeWrite)
	report := func(opened int32) map[string]any {
		return map[string]any{"issue_id": issue.ID, "delivered": 480, "opened": opened, "bounced": 5}
	}

	created := provider.Post("deliveries", report(0)).AssertStatus(http.StatusCreated)
	if etag := created.Header.Get("ETag"); etag != "" {
		t.Errorf("a report has no version to send back, and its answer has the ETag %s", etag)
	}
	if read := created.JSON[map[string]any](); read["delivered"] != float64(480) || read["opened"] != float64(0) || len(read) != 4 {
		t.Errorf("the created delivery reads %v", read)
	}
	delivery, err := model.Query[models.Delivery]().WhereEq("issue_id", issue.ID).First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	// An issue has one delivery, which the provider reports again as it changes.
	halogentest.AssertProblem(t, provider.Post("deliveries", report(0)), http.StatusUnprocessableEntity, "/issue_id")
	halogentest.AssertProblem(t, provider.Patch("deliveries", delivery.ID, report(481)), http.StatusUnprocessableEntity, "/opened")
	opened := provider.Patch("deliveries", delivery.ID, report(212)).AssertOK()
	if read := opened.JSON[map[string]any](); read["opened"] != float64(212) {
		t.Errorf("the reported delivery reads %v", read)
	}
	if saved := client.Find[models.Delivery](delivery.ID); saved.Opened != 212 {
		t.Errorf("the delivery holds %d opens", saved.Opened)
	}
}

func TestAReportOfTheWrongShapeIsRefusedByItsMember(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	issue := unreported(t, ctx)
	provider := halogentest.NewAPI(t, client, "admin", "/admin/forge/api", tests.Staff(t, ctx, models.RoleEditor)).Scopes(ai.ScopeWrite)
	for member, value := range map[string]any{"bounced": "five", "desk": "news"} {
		report := map[string]any{"issue_id": issue.ID, "delivered": 480, "opened": 0, "bounced": 5}
		report[member] = value
		refused := provider.Post("deliveries", report)
		halogentest.AssertProblem(t, refused, http.StatusUnprocessableEntity, "/"+member)
		for _, name := range []string{"int32", "ReportedDelivery", "Go "} {
			if strings.Contains(string(refused.Body), name) {
				t.Errorf("the answer names %q: %s", name, refused.Body)
			}
		}
	}
}

func TestAnIssueOfTheOtherTitleTakesNoReportThroughThisOne(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	anvil, err := model.Query[models.Publication]().WhereEq("slug", "anvil").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	theirs, err := model.Query[models.Issue]().WhereEq("publication_id", anvil.ID).WhereEq("number", 1).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	editor := halogentest.NewAPI(t, client, "admin", "/admin/forge/api", tests.Staff(t, ctx, models.RoleEditor)).Scopes(ai.ScopeWrite)

	halogentest.AssertProblem(t, editor.Post("deliveries", map[string]any{"issue_id": theirs.ID, "delivered": 60, "opened": 12, "bounced": 0}), http.StatusUnprocessableEntity, "/issue_id")
	if exists, err := model.Query[models.Delivery]().WhereEq("issue_id", theirs.ID).Exists(ctx); err != nil || exists {
		t.Errorf("the other title's issue has a delivery: %v, %v", exists, err)
	}
}

func TestABoardMemberReadsTheDeliveriesAndReportsNone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	board := halogentest.NewAPI(t, client, "admin", "/admin/forge/api", tests.Staff(t, ctx, models.RoleViewer)).Scopes(ai.ScopeRead, ai.ScopeWrite)

	listed := board.Index("deliveries").AssertOK().JSON[struct {
		Data []map[string]any `json:"data"`
	}]()
	if len(listed.Data) != 3 {
		t.Fatalf("the board reads %d deliveries: %v", len(listed.Data), listed.Data)
	}
	for _, delivery := range listed.Data {
		if len(delivery) != 4 || delivery["delivered"] == nil {
			t.Errorf("a delivery reads %v, not its stats", delivery)
		}
	}
	issue := unreported(t, ctx)
	halogentest.AssertProblemStatus(t, board.Post("deliveries", map[string]any{"issue_id": issue.ID, "delivered": 1, "opened": 0, "bounced": 0}), http.StatusForbidden)
}

func TestTheDeliveriesHaveNoPages(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor)
	for _, path := range []string{"/admin/forge/deliveries", "/admin/forge/deliveries/create", "/admin/forge/deliveries/1"} {
		editor.Get(path).AssertStatus(http.StatusNotFound)
	}
}

func TestTheApplicationsCodeReportsADeliveryAsAScriptDoes(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	issue, editor, forge := unreported(t, ctx), tests.Staff(t, ctx, models.RoleEditor), tests.Forge(t, ctx)
	admin, err := halogen.For[models.User]().Panel(ctx, "admin")
	if err != nil {
		t.Fatal(err)
	}
	// An issue belongs to its title, so a report outside of one finds none.
	outside, err := admin.Records(ctx, editor, "deliveries")
	if err != nil {
		t.Fatal(err)
	}
	report := map[string]any{"issue_id": issue.ID, "delivered": 120, "opened": 30, "bounced": 1}
	if _, err := outside.Create(ctx, report); err == nil {
		t.Error("a report outside of a title created a delivery")
	}

	if ctx, err = admin.InTenant(ctx, &forge); err != nil {
		t.Fatal(err)
	}
	deliveries, err := admin.Records(ctx, editor, "deliveries")
	if err != nil {
		t.Fatal(err)
	}
	written, err := deliveries.Create(ctx, report)
	if err != nil {
		t.Fatal(err)
	}
	read, err := deliveries.Read(ctx, written.Key)
	if err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(read.Attributes, json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}
	want, err := json.Marshal(report, json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}
	if string(got) != string(want) {
		t.Errorf("the delivery reads %s, not %s", got, want)
	}
}
