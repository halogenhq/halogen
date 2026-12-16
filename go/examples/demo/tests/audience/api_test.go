package audience

import (
	"net/http"
	"strconv"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// The newsletter's scheduler through the newsroom's HTTP API: it sends the
// week's issue, which runs on the queue, so the call answers 202 at once
// with the URL of the run, where the scheduler follows the send to its end.
// Another staff member's token finds no such run.

func TestTheSchedulerFollowsTheSendItStartedAtItsRunURL(t *testing.T) {
	client := tests.New(t, laraveltest.Queue("database"))
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	reader := models.Subscriber{PublicationID: forge.ID, Email: "ada@example.com", FirstName: "Ada", Status: models.SubscriberStatusSubscribed}
	ready := models.Issue{PublicationID: forge.ID, Number: 102, Subject: "Rust 1.92 lands", Sections: db.JSON[[]models.IssueSection]{V: []models.IssueSection{
		{Type: models.IssueSectionHeading, Data: map[string]any{"content": "This week"}},
	}}}
	if err := model.Create(ctx, &reader); err != nil {
		t.Fatal(err)
	}
	if err := model.Create(ctx, &ready); err != nil {
		t.Fatal(err)
	}
	mailtest.New(client)
	notificationtest.New(client)
	scheduler := halogentest.NewAPI(t, client, "admin", "/admin/forge/api", tests.Staff(t, ctx, models.RoleEditor)).Scopes(ai.ScopeRead, ai.ScopeActions)
	key := strconv.FormatInt(ready.ID, 10)

	started := scheduler.Action[admin.SendIssue](map[string]any{"selection": map[string]any{"keys": []string{key}}})
	halogentest.AssertRunQueued(t, started)
	started.AssertHeader("Cache-Control", "no-store")
	location := started.Header.Get("Location")
	if run := started.JSON[map[string]any]()["run"]; run != location {
		t.Errorf("the 202 names the run %v, not its Location %s", run, location)
	}
	if status := client.Find[models.Issue](ready.ID).Status; status != models.IssueStatusDraft {
		t.Errorf("the request left the issue %s", status)
	}

	going := scheduler.Run(location).AssertOK().JSON[map[string]any]()
	if going["action"] != "send-issue" || going["status"] != "queued" {
		t.Errorf("the run reads %v", going)
	}
	if _, ok := going["records"]; ok {
		t.Errorf("a run that hasn't ended tells its records: %v", going)
	}

	// Another member of staff, even one who sends issues too, finds no run of
	// theirs there.
	colleague := tests.Hire(t, ctx, models.RoleEditor, "colleague@forge.example")
	halogentest.AssertProblemStatus(t, halogentest.NewAPI(t, client, "admin", "/admin/forge/api", colleague).Run(location), http.StatusNotFound)

	client.Command("queue:work --stop-when-empty").AssertSuccessful()
	if status := client.Find[models.Issue](ready.ID).Status; status != models.IssueStatusSent {
		t.Errorf("the run left the issue %s", status)
	}

	ended := scheduler.Run(location).AssertOK().JSON[struct {
		Status   string                 `json:"status"`
		Progress int                    `json:"progress"`
		Records  []schema.RecordOutcome `json:"records"`
	}]()
	if ended.Status != "finished" || ended.Progress != 100 {
		t.Errorf("the ended run is %s at %d%%", ended.Status, ended.Progress)
	}
	if len(ended.Records) != 1 || ended.Records[0].Key != key || ended.Records[0].Outcome != schema.OutcomeSucceeded {
		t.Errorf("the ended run tells %+v", ended.Records)
	}
}
