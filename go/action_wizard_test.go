package halogen_test

import (
	"context"
	"net/http"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
)

// scheduleMeetup is a page action whose modal is a wizard of two steps.
type scheduleMeetup struct{ scheduled *[]meetupPlan }

// meetupPlan is what the wizard's steps collect.
type meetupPlan struct {
	Venue string `json:"venue"`
	Title string `json:"title"`
}

func (scheduleMeetup) Definition(d *action.Definition[struct{}, meetupPlan]) *action.Definition[struct{}, meetupPlan] {
	return d.Schema(func(in *meetupPlan) []form.Component {
		return []form.Component{form.NewWizard().
			Step(form.NewStep("Venue").Schema(form.NewTextInput(&in.Venue).Required())).
			Step(form.NewStep("Meetup").Schema(form.NewTextInput(&in.Title).Required()))}
	})
}

func (scheduleMeetup) Authorize(context.Context, *staffer) error { return nil }

func (a scheduleMeetup) Handle(_ context.Context, _ *staffer, plan meetupPlan) (*action.Result, error) {
	*a.scheduled = append(*a.scheduled, plan)

	return action.Success("Scheduled."), nil
}

func TestAWizardInAModalValidatesEachStepBeforeTheRun(t *testing.T) {
	var scheduled []meetupPlan
	count := 0
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).CustomPages(
		halogen.NewCustomPage(tallyPage{&count}).HeaderActions(action.NewPageAction(scheduleMeetup{&scheduled})),
	).AssetModules(testModule(renderer).Pages("Tally"))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})
	editor := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 1}) }).
		WithHeader("Referer", "/admin/tally")

	// The first step's fields alone, as the wizard checks them before the
	// next step opens.
	step := editor.WithHeader("Precognition", "true").WithHeader("Precognition-Validate-Only", "venue")
	step.PostJSON("/admin/tally/actions/schedule-meetup", map[string]any{"venue": "The Hall"}).
		AssertStatus(http.StatusNoContent).
		AssertHeader("Precognition-Success", "true")
	step.PostJSON("/admin/tally/actions/schedule-meetup", map[string]any{"venue": ""}).
		AssertStatus(http.StatusUnprocessableEntity)
	if len(scheduled) != 0 {
		t.Fatalf("a step's check ran the action: %v", scheduled)
	}

	editor.WithoutRedirects().PostJSON("/admin/tally/actions/schedule-meetup", map[string]any{"venue": "The Hall"}).
		AssertStatus(http.StatusUnprocessableEntity)
	editor.WithoutRedirects().PostJSON("/admin/tally/actions/schedule-meetup", map[string]any{"venue": "The Hall", "title": "Go meetup"}).
		AssertRedirect("/admin/tally")
	if len(scheduled) != 1 || scheduled[0] != (meetupPlan{Venue: "The Hall", Title: "Go meetup"}) {
		t.Errorf("the run scheduled %v", scheduled)
	}
}
