package staff_test

import (
	"net/http"
	"slices"
	"strings"
	"testing"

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

func TestAConversationIsItsOwnersAlone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor, colleague := tests.Staff(t, ctx, models.RoleEditor), tests.Staff(t, ctx, models.RoleAuthor)
	halogentest.FakeAssistant(t, client).Script(halogentest.TextReply("Noted."))
	answer := halogentest.NewAssistant(t, client, forgeAssistant, editor).Send("Remember the deadline.").AssertText("Noted.")

	path := forgeAssistant + "/assistant/conversations/" + answer.Message.Metadata.ConversationID
	client.ActingAs(colleague).Get(path).AssertStatus(http.StatusNotFound)
	client.ActingAs(colleague).DeleteJSON(path, nil).AssertStatus(http.StatusNotFound)
	client.ActingAs(editor).Get(path).AssertOK()
}

func TestAMessageOfSpacesAloneOpensNoConversation(t *testing.T) {
	client := tests.New(t)
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	provider := halogentest.FakeAssistant(t, client)
	halogentest.NewAssistant(t, client, forgeAssistant, editor)

	client.ActingAs(editor).PostJSON(forgeAssistant+"/assistant/conversations", map[string]any{"text": "   "}).
		AssertStatus(http.StatusUnprocessableEntity)
	client.ActingAs(editor).PostJSON(forgeAssistant+"/assistant/conversations", map[string]any{"text": strings.Repeat("é", 10_001)}).
		AssertStatus(http.StatusUnprocessableEntity)
	provider.AssertNotPrompted()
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
	provider.AssertSent(func(step assistant.StepRequest) bool { return halogentest.StepContains(step, "sort=-published_at") })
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
