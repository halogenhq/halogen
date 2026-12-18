package staff_test

import (
	"context"
	"sync/atomic"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

var rebuilt atomic.Int32

type rebuildIndex struct{}

func (rebuildIndex) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Rebuild the search index")
}

func (rebuildIndex) Authorize(context.Context, *models.User) error { return nil }

func (rebuildIndex) Handle(context.Context, *models.User, struct{}) (*action.Result, error) {
	rebuilt.Add(1)

	return action.Success("Rebuilt."), nil
}

// The Forge opens no action of its panel to the assistant, so a desk of the test's own does.
func TestTheAssistantProposesAnActionOfThePanelThatItOpensAndRunsItOnceApproved(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	desk := halogen.NewPanel("desk", policies.Admin.ViewPanel).Renderer(renderer).
		Actions(action.NewPanelAction(rebuildIndex{})).
		Conversations(admin.Conversations).
		Assistant(assistant.New().Action[rebuildIndex]())
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, desk)
	}))
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("run-action", map[string]any{"action": "rebuild-index"}),
		halogentest.TextReply("The index is rebuilt."),
	)
	staff := halogentest.NewAssistant(t, client, "/desk", tests.Staff(t, client.Context(), models.RoleEditor))
	before := rebuilt.Load()

	asked := staff.Send("Rebuild the search index").AssertStatus(schema.MessageStatusAwaitingApproval).AssertProposed("run-action")
	if rebuilt.Load() != before {
		t.Fatal("the action ran before the editor approved it")
	}

	staff.Approve(asked).AssertToolCalled("run-action").AssertText("The index is rebuilt.")
	if rebuilt.Load() != before+1 {
		t.Errorf("the approved action ran %d times, not once", rebuilt.Load()-before)
	}
}
