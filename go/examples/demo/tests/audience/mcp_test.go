package audience

import (
	"context"
	"slices"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queuetest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// The audience through the newsroom's MCP server, under The Forge:
// subscribers open nothing to AI clients, so their personal data reaches no
// client, whoever connects it and whatever its token grants, and an editor's
// agent sends the week's issue on the queue and follows the send as a task.

func agentOf(t *testing.T, client *laraveltest.Client, user *models.User) *halogentest.MCP {
	t.Helper()

	return halogentest.NewMCP(t, client, "admin", "/admin/forge/mcp", user).Scopes(ai.ScopeRead, ai.ScopeActions)
}

// follower is user's client, which answers forms and polls tasks.
func follower(t *testing.T, client *laraveltest.Client, user *models.User) *halogentest.MCP {
	t.Helper()

	return agentOf(t, client, user).Capabilities(map[string]any{
		"elicitation": map[string]any{"form": map[string]any{}},
		"extensions":  map[string]any{"io.modelcontextprotocol/tasks": map[string]any{}},
	})
}

func readyIssue(t *testing.T, ctx context.Context, number int32) models.Issue {
	t.Helper()
	issue := models.Issue{PublicationID: tests.Forge(t, ctx).ID, Number: number, Subject: "Rust 1.92 lands", Sections: db.JSON[[]models.IssueSection]{V: []models.IssueSection{
		{Type: models.IssueSectionHeading, Data: map[string]any{"content": "This week"}},
	}}}
	if err := model.Create(ctx, &issue); err != nil {
		t.Fatal(err)
	}

	return issue
}

// send has the client send issue, as its user confirms.
func send(t *testing.T, mcp *halogentest.MCP, issue models.Issue) *halogentest.MCPToolResult {
	t.Helper()
	asked := mcp.Tool("run-action", map[string]any{"resource": "issues", "action": "send-issue", "keys": []int64{issue.ID}})
	if message := asked.AssertInputRequired(); message != "Send “Rust 1.92 lands”?" {
		t.Errorf("the client asks %q", message)
	}

	return mcp.Accept(asked)
}

func TestSubscribersReachNoAIClient(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	reader := models.Subscriber{PublicationID: tests.Forge(t, ctx).ID, Email: "linh@readers.test", FirstName: "Linh", Status: models.SubscriberStatusSubscribed}
	if err := model.Create(ctx, &reader); err != nil {
		t.Fatal(err)
	}
	mcp := agentOf(t, client, tests.Staff(t, ctx, models.RoleAdmin)).Scopes(ai.Scopes()...)

	var slugs []string
	for _, resource := range mcp.Tool("describe-resources", nil).AssertOK().Structured[struct {
		Resources []struct {
			Resource string `json:"resource"`
		} `json:"resources"`
	}]().Resources {
		slugs = append(slugs, resource.Resource)
	}
	if !slices.Contains(slugs, "issues") || slices.Contains(slugs, "subscribers") {
		t.Errorf("the title opens %v", slugs)
	}
	for tool, arguments := range map[string]map[string]any{
		"describe-resources": {},
		"list-records":       {},
		"get-record":         {"key": reader.ID},
		"update-record":      {"key": reader.ID, "version": 1, "values": map[string]any{"first_name": "Mai"}},
		"delete-record":      {"key": reader.ID},
		"run-action":         {"action": "unsubscribe-selected", "keys": []int64{reader.ID}},
	} {
		arguments["resource"] = "subscribers"
		mcp.Tool(tool, arguments).AssertToolError("not_found")
	}
	if text := mcp.Tool("search-records", map[string]any{"query": "linh@readers.test"}).AssertOK().Text(); strings.Contains(text, "linh@readers.test") {
		t.Errorf("the search finds the reader: %s", text)
	}
}

func TestAnEditorsAgentFollowsTheIssuesSendAsATask(t *testing.T) {
	client := tests.New(t, laraveltest.Queue("database"))
	ctx := client.Context()
	ready := readyIssue(t, ctx, 102)
	editor := tests.Staff(t, ctx, models.RoleEditor)
	mcp := follower(t, client, editor)

	task := send(t, mcp, ready).AssertTaskStarted()
	mcp.GetTask(task).AssertOK().AssertJSONPath("result.status", "working").AssertJSONPath("result.pollIntervalMs", 5000)

	// Another editor's client finds no such task, nor does the editor's other
	// client, and neither can cancel it.
	for _, other := range []*halogentest.MCP{
		follower(t, client, tests.Hire(t, ctx, models.RoleEditor, "colleague@forge.example")), follower(t, client, editor),
	} {
		other.GetTask(task).AssertErrorCode(-32602)
		other.CancelTask(task).AssertErrorCode(-32602)
	}
	mcp.GetTask("forged").AssertErrorCode(-32602)
	mcp.GetTask(task).AssertOK().AssertJSONPath("result.status", "working")

	mcp.CancelTask(task).AssertOK()
	mcp.GetTask(task).AssertOK().AssertJSONPath("result.status", "cancelled")
	client.Command("queue:work --stop-when-empty").AssertSuccessful()
	if status := client.Find[models.Issue](ready.ID).Status; status != models.IssueStatusDraft {
		t.Errorf("the cancelled send left the issue %s", status)
	}
}

func TestAFinishedTaskReportsEachRecordsOutcome(t *testing.T) {
	client := tests.New(t, laraveltest.Queue("database"))
	ctx := client.Context()
	ready := readyIssue(t, ctx, 104)
	mailtest.New(client)
	notificationtest.New(client)
	mcp := follower(t, client, tests.Staff(t, ctx, models.RoleEditor))

	task := send(t, mcp, ready).AssertTaskStarted()
	client.Command("queue:work --stop-when-empty").AssertSuccessful()

	if status := client.Find[models.Issue](ready.ID).Status; status != models.IssueStatusSent {
		t.Errorf("the task left the issue %s", status)
	}
	mcp.GetTask(task).AssertOK().AssertJSONPath("result.status", "completed").
		AssertJSONPath("result.result.structuredContent.records.0.key", strconv.FormatInt(ready.ID, 10)).
		AssertJSONPath("result.result.structuredContent.records.0.outcome", "succeeded").
		AssertJSONMissingPath("result.result.structuredContent.records.1")
}

func TestWithoutTasksTheSendAnswersItsRunAtOnce(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	ready := readyIssue(t, ctx, 103)
	queued := queuetest.New(client)

	sent := send(t, agentOf(t, client, tests.Staff(t, ctx, models.RoleEditor)), ready).AssertOK().AssertStructured(map[string]any{
		"resource": "issues", "action": "send-issue", "queued": true, "label": "Send", "records": 1,
	})
	if sent.Structured[struct {
		Run string `json:"run"`
	}]().Run == "" {
		t.Error("the answer names no run")
	}
	halogentest.AssertActionQueued(t, queued, "issues", "send-issue")
}
