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

type scheduleMeetup struct{ scheduled *[]meetupPlan }

type meetupPlan struct {
	Venue string `json:"venue"`
	Title string `json:"title"`
}

func (scheduleMeetup) Definition(d *action.Definition[struct{}, meetupPlan]) *action.Definition[struct{}, meetupPlan] {
	return d.Schema(meetupSteps)
}

func meetupSteps(in *meetupPlan) []form.Component {
	return []form.Component{form.NewWizard().
		Step(form.NewStep("Venue").Schema(form.NewTextInput(&in.Venue).Required()).
			AfterValidation(func(_ context.Context, state *form.State) error {
				venue, _ := state.Get(&in.Venue)
				state.Set(&in.Title, "Meetup at "+venue)
				return nil
			})).
		Step(form.NewStep("Meetup").Schema(form.NewTextInput(&in.Title).Required()))}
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
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 1}) }).
		WithHeader("Referer", "/admin/tally")

	// The first step's fields alone, as the wizard checks them before the
	// next step opens.
	step := editor.WithPrecognition().WithHeader("Precognition-Validate-Only", "venue")
	step.PostJSON("/admin/tally/actions/schedule-meetup", map[string]any{"venue": " The Hall "}).
		AssertSuccessfulPrecognition().
		AssertHeader("Halogen-Form-State", "%7B%22state%22%3A%7B%22title%22%3A%22Meetup%20at%20The%20Hall%22%7D%7D")
	step.PostJSON("/admin/tally/actions/schedule-meetup", map[string]any{"venue": ""}).
		AssertStatus(http.StatusUnprocessableEntity).
		AssertHeaderMissing("Halogen-Form-State")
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

type redirectAlong struct{}

func (redirectAlong) Definition(d *action.Definition[consignment, meetupPlan]) *action.Definition[consignment, meetupPlan] {
	return d.Schema(meetupSteps)
}

func (redirectAlong) Authorize(context.Context, *staffer, *consignment) error { return nil }

func (redirectAlong) Handle(context.Context, *consignment, *staffer, meetupPlan) error { return nil }

func TestAStepOfABulkActionsModalReadsTheInputBesideTheSelection(t *testing.T) {
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	store := &consignments{rows: []consignment{{Name: "books"}}}
	panel := halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).
		Resources(consignmentResource(store).ToolbarActions(action.NewBulkAction(redirectAlong{})))

	laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1}).
		WithPrecognition().WithHeader("Precognition-Validate-Only", "venue").
		PostJSON("/admin/consignments/bulk-actions/redirect-along", map[string]any{"keys": []string{"books"}, "input": map[string]any{"venue": "The Hall"}}).
		AssertSuccessfulPrecognition().
		AssertHeader("Halogen-Form-State", "%7B%22state%22%3A%7B%22title%22%3A%22Meetup%20at%20The%20Hall%22%7D%7D")
}
