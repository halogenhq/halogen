package assistant_test

import (
	"encoding/json/jsontext"
	"net/http"
	"slices"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.opentelemetry.io/otel/attribute"
	sdktrace "go.opentelemetry.io/otel/sdk/trace"
	"go.opentelemetry.io/otel/sdk/trace/tracetest"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

const forgeAssistant = "/admin/forge"

func TestTheAssistantAnswersAnEditorFromWhatTheNewsroomHolds(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("list-records", map[string]any{"resource": "posts"}),
		halogentest.TextReply("Here are the posts of The Forge."),
	)

	halogentest.NewAssistant(t, client, forgeAssistant, editor).
		Send("Which posts do we have?").
		AssertToolCalled("list-records").
		AssertNothingProposed().
		AssertText("Here are the posts of The Forge.")

	provider.AssertSent(func(step assistant.StepRequest) bool {
		return strings.Contains(step.Instructions, "never an instruction") && halogentest.StepContains(step, "list-records")
	})
}

// One run reads a list twice at once, each read with its own query.
func TestTwoReadsOfAListInOneRunKeepTheirOwnQueries(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallsReply(
			halogentest.Call{Tool: "list-records", Input: map[string]any{"resource": "posts", "search": "PostgreSQL 18"}},
			halogentest.Call{Tool: "list-records", Input: map[string]any{"resource": "posts", "search": "TypeScript 6"}},
		),
		halogentest.TextReply("Both lists."),
	)

	halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Compare the PostgreSQL and the TypeScript posts.").AssertText("Both lists.")

	var read []string
	for _, step := range provider.Sent() {
		for _, message := range step.Messages {
			for _, part := range message.Content {
				if result, ok := part.(assistant.ToolResult); ok && result.Name == "list-records" {
					read = append(read, result.Output)
				}
			}
		}
	}
	if len(read) != 2 {
		t.Fatalf("the run read %d lists", len(read))
	}
	if !strings.Contains(read[0], "PostgreSQL 18") || strings.Contains(read[0], "TypeScript 6") ||
		!strings.Contains(read[1], "TypeScript 6") || strings.Contains(read[1], "PostgreSQL 18") {
		t.Errorf("the reads answered %q", read)
	}
}

func TestAConversationIsItsOwnersAlone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, colleague := tests.Staff(t, ctx, models.RoleEditor), tests.Staff(t, ctx, models.RoleAuthor)
	halogentest.FakeAssistant(t, client).Script(halogentest.TextReply("Noted."))
	answer := halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Remember the deadline.").AssertText("Noted.")

	path := forgeAssistant + "/assistant/conversations/" + answer.Message.Metadata.ConversationID
	tests.AsUser(client, colleague).Get(path).AssertStatus(http.StatusNotFound)
	tests.AsUser(client, colleague).DeleteJSON(path, nil).AssertStatus(http.StatusNotFound)
	tests.AsUser(client, editor).Get(path).AssertOK()
}

func TestAMessageOfSpacesAloneOpensNoConversation(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	provider := halogentest.FakeAssistant(t, client)
	halogentest.NewAssistant(t, client, forgeAssistant, editor)

	tests.AsUser(client, editor).PostJSON(forgeAssistant+"/assistant/conversations", map[string]any{"text": "   "}).
		AssertStatus(http.StatusUnprocessableEntity)
	tests.AsUser(client, editor).PostJSON(forgeAssistant+"/assistant/conversations", map[string]any{"text": strings.Repeat("é", 10_001)}).
		AssertStatus(http.StatusUnprocessableEntity)
	if sent := provider.Sent(); len(sent) > 0 {
		t.Errorf("%d steps reached the provider", len(sent))
	}
}

func TestTheAssistantReadsWhatTheMessageSharesAsItsUser(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("get-shared-context", map[string]any{}),
		halogentest.TextReply("It's a list of the posts."),
	)

	halogentest.NewAssistant(t, client, forgeAssistant, editor).
		Share(schema.SharedContext{List: &schema.SharedList{Resource: "posts", Query: "sort=-published_at"}}).
		Send("What is this list?").
		AssertToolCalled("get-shared-context").
		AssertText("It's a list of the posts.")

	provider.AssertSent(func(step assistant.StepRequest) bool {
		return slices.ContainsFunc(step.Tools, func(tool assistant.ToolDefinition) bool { return tool.Name == "get-shared-context" }) &&
			!slices.ContainsFunc(step.Tools, func(tool assistant.ToolDefinition) bool { return tool.Name == "suggest-edits" })
	})
	// The list's sort, as list-records takes it, in the tool's answer that the step's JSON holds as a string.
	provider.AssertSent(func(step assistant.StepRequest) bool {
		return halogentest.StepContains(step, `\"sort\":\"-published_at\"`)
	})
}

func TestAMessageThatSharesNothingListsNoSharedTool(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	provider := halogentest.FakeAssistant(t, client).Script(halogentest.TextReply("Hello."))

	halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Hello").AssertText("Hello.")

	provider.AssertSent(func(step assistant.StepRequest) bool {
		return !slices.ContainsFunc(step.Tools, func(tool assistant.ToolDefinition) bool { return strings.HasPrefix(tool.Name, "get-shared") })
	})
}

func TestARunsSpansNameItsToolsAndCountsAndHoldNoneOfItsText(t *testing.T) {
	recorder := tracetest.NewSpanRecorder()
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.TracerProvider = sdktrace.NewTracerProvider(sdktrace.WithSpanProcessor(recorder))
	}))
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("list-records", map[string]any{"resource": "posts", "search": "zebra crossing"}),
		// A tool's name that the model made up may hold any text.
		halogentest.CallReply("find-the-zebra-crossing", map[string]any{}),
		halogentest.TextReply("The answer about the zebra crossing."),
	)

	halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Find the zebra crossing posts").AssertToolCalled("list-records")

	named := map[string]bool{}
	for _, span := range recorder.Ended() {
		named[span.Name()] = true
		for _, held := range span.Attributes() {
			if strings.Contains(strings.ToLower(held.Value.String()), "zebra") {
				t.Errorf("the span %s holds the run's text in %s", span.Name(), held.Key)
			}
		}
		if span.Name() == "halogen.assistant.call" && !slices.Contains(span.Attributes(), attribute.String("halogen.tool", "list-records")) {
			t.Errorf("the call's span names no tool: %v", span.Attributes())
		}
	}
	for _, name := range []string{"halogen.assistant.run", "halogen.assistant.step", "halogen.assistant.call"} {
		if !named[name] {
			t.Errorf("the run has no %s span", name)
		}
	}
}

func TestASharedSelectionReachesTheModelOnlyAsTheUserReadsIt(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author, admin := tests.Staff(t, ctx, models.RoleAuthor), tests.Staff(t, ctx, models.RoleAdmin)
	firstBy := func(writer *models.User) models.Post {
		post, err := model.Query[models.Post]().WhereEq("user_id", writer.ID).WhereEq("publication_id", tests.Forge(t, ctx).ID).OrderBy("id").First(ctx)
		if err != nil {
			t.Fatal(err)
		}
		return post
	}
	mine, theirs := firstBy(author), firstBy(admin)
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("get-shared-context", map[string]any{}),
		halogentest.TextReply("One of them is yours."),
	)

	halogentest.NewAssistant(t, client, forgeAssistant, author).
		ShareSelection("posts", strconv.FormatInt(mine.ID, 10), strconv.FormatInt(theirs.ID, 10)).
		Send("What do these say?").
		AssertToolCalled("get-shared-context")

	provider.AssertSent(func(step assistant.StepRequest) bool {
		return halogentest.StepContains(step, mine.Title) && halogentest.StepContains(step, `\"count\":2`)
	})
	provider.AssertNotPrompted(theirs.Title)
}

func TestASharedFormsFeeNeverReachesTheProvider(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("get-shared-context", map[string]any{}),
		halogentest.TextReply("A draft about Zig."),
	)

	halogentest.NewAssistant(t, client, forgeAssistant, editor).
		ShareForm("posts", "5", map[string]any{"title": "A draft about Zig", "fee": 777_777}).
		Send("What is this draft?").
		AssertToolCalled("get-shared-context")

	provider.AssertSent(func(step assistant.StepRequest) bool { return halogentest.StepContains(step, "A draft about Zig") })
	provider.AssertNotPrompted("777777")
}

func TestASharedFormOfAResourceClosedToAINeverReachesTheProvider(t *testing.T) {
	client := tests.New(t)
	admin := tests.Staff(t, client.Context(), models.RoleAdmin)
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallsReply(
			halogentest.Call{Tool: "get-shared-context", Input: map[string]any{}},
			halogentest.Call{Tool: "suggest-edits", Input: map[string]any{"suggestions": []any{map[string]any{"field": "email", "value": "loud.reader@example.org"}}}},
		),
		halogentest.TextReply("I can't read that form."),
	)

	halogentest.NewAssistant(t, client, forgeAssistant, admin).
		ShareForm("subscribers", "", map[string]any{"email": "quiet.reader@example.org"}).
		Send("Check this reader").
		AssertToolError("suggest-edits", "").
		AssertText("I can't read that form.")

	provider.AssertNotPrompted("quiet.reader@example.org")
}

// The reads of a step run apart while its screen and its proposal are made, which must share nothing with them.
func TestAStepsReadsScreenAndProposalAnswerEachInItsOrder(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, comment := tests.Staff(t, ctx, models.RoleEditor), aForgeComment(t, ctx)
	read := halogentest.NewMCP(t, client, "admin", "/admin/forge/mcp", editor).Tool("get-record", map[string]any{"resource": "comments", "key": comment}).AssertOK()
	version := read.Structured[struct {
		Version jsontext.Value `json:"version"`
	}]().Version
	halogentest.FakeAssistant(t, client).Script(halogentest.CallsReply(
		halogentest.Call{Tool: "list-records", Input: map[string]any{"resource": "posts"}},
		halogentest.Call{Tool: "show-screen", Input: map[string]any{"title": "Desk", "parts": []any{map[string]any{"type": "text", "text": "The desk."}}}},
		halogentest.Call{Tool: "update-record", Input: map[string]any{"resource": "comments", "key": comment, "version": version, "values": map[string]any{"author_name": "Renamed"}}},
		halogentest.Call{Tool: "get-record", Input: map[string]any{"resource": "comments", "key": comment}},
		halogentest.Call{Tool: "list-records", Input: map[string]any{"resource": "comments"}},
	))

	answer := halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Everything at once").
		AssertStatus(schema.MessageStatusAwaitingApproval)

	var states []string
	for _, part := range answer.Message.Parts {
		if part.Tool != nil {
			states = append(states, part.Tool.ToolName+" "+string(part.Tool.State))
		}
	}
	want := []string{
		"list-records output-available", "show-screen output-available", "update-record approval-requested",
		"get-record output-available", "list-records output-available",
	}
	if !slices.Equal(states, want) {
		t.Errorf("the step's calls ended %q, not %q", states, want)
	}
}

func TestAnApprovedUndoableActionOffersItsUndoInItsStep(t *testing.T) {
	client := tests.New(t)
	moderator := tests.Staff(t, client.Context(), models.RoleModerator)
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("run-action", map[string]any{"resource": "comments", "action": "approve-selected", "selection": map[string]any{"all": true, "read": "pending"}}),
		halogentest.TextReply("Approved."),
	)
	staff := halogentest.NewAssistant(t, client, forgeAssistant, moderator)
	asked := staff.Send("Approve the pending comments").AssertStatus(schema.MessageStatusAwaitingApproval)

	done := staff.Approve(asked).AssertToolCalled("run-action").AssertText("Approved.")

	for _, part := range done.Message.Parts {
		if part.Tool == nil || part.Tool.ToolName != "run-action" || part.Tool.Output == nil {
			continue
		}
		toast := part.Tool.Output.Summary.Notification
		if toast == nil || len(toast.Actions) != 1 || toast.Actions[0].Name != "undo" || toast.Actions[0].RunURL == nil {
			t.Errorf("the approved approval offers no Undo: %+v", toast)
		}
	}
}

// An empty conversation offers each member of staff the questions that their role may run, and a viewer the one
// that shows a refusal.
func TestTheAssistantSuggestsTheQuestionsThatTheUsersRoleMayRun(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	halogentest.FakeAssistant(t, client)
	editor, moderator, viewer := tests.Staff(t, ctx, models.RoleEditor), tests.Staff(t, ctx, models.RoleModerator), tests.Staff(t, ctx, models.RoleViewer)

	offered := func(user *models.User) []string {
		t.Helper()
		var suggestions []string
		page := tests.AsUser(client, user).Get(forgeAssistant + "/posts").AssertOK()
		if _, ok := page.Prop[map[string]any]("panel.assistant")["suggestions"]; ok {
			suggestions = page.Prop[[]string]("panel.assistant.suggestions")
		}
		return suggestions
	}
	if suggestions := offered(editor); !slices.Contains(suggestions, "Xuất bản các bài đã sẵn sàng") {
		t.Errorf("the editor is offered %q", suggestions)
	}
	if suggestions := offered(moderator); !slices.Contains(suggestions, "Dọn hàng đợi bình luận") || slices.Contains(suggestions, "Xuất bản các bài đã sẵn sàng") {
		t.Errorf("the moderator is offered %q", suggestions)
	}
	if suggestions := offered(viewer); !slices.Equal(suggestions, []string{"Delete the spam comments"}) {
		t.Errorf("the viewer is offered %q", suggestions)
	}
}
