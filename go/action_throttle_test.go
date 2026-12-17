package halogen_test

import (
	"context"
	"fmt"
	"math"
	"net/http"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/rate"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

// Once a minute, which limit sets.
type testEmail struct {
	sent  *int
	limit func(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}]
}

func (e testEmail) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return e.limit(d)
}

func (testEmail) Authorize(context.Context, *staffer) error { return nil }

func (e testEmail) Handle(context.Context, *staffer, struct{}) (*action.Result, error) {
	*e.sent++

	return action.Success("Sent."), nil
}

func onceAMinute(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.RateLimit(rate.PerMinute(1)).
		RateLimitedNotificationFunc(func(wait time.Duration) action.Notification {
			return halogen.NewNotification("One test email a minute").
				Body(fmt.Sprintf("Send the next one in %d seconds.", int(math.Ceil(wait.Seconds())))).
				Status(schema.StatusWarning)
		})
}

func TestARunOverTheActionsRateLimitShowsItsOwnToast(t *testing.T) {
	sent, count := 0, 0
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).CustomPages(
		halogen.NewCustomPage(tallyPage{&count}).HeaderActions(action.NewPageAction(testEmail{&sent, onceAMinute})),
	).AssetModules(testModule(renderer).Pages("Tally"))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 1}) })

	editor.WithoutRedirects().WithHeader("Referer", "/admin/tally").
		PostJSON("/admin/tally/actions/test-email", map[string]any{}).
		AssertRedirect("/admin/tally")
	editor.WithHeader("Referer", "/admin/tally").
		PostJSON("/admin/tally/actions/test-email", map[string]any{}).
		AssertStatus(http.StatusTooManyRequests)
	// The toast waits in the session for the page that the browser stays on.
	editor.Get("/admin/tally").
		AssertFlash("toasts.0.title", "One test email a minute").
		AssertFlash("toasts.0.status", "warning")
	if sent != 1 {
		t.Errorf("the action sent %d emails", sent)
	}
}

type captioning struct {
	Text string `json:"text"`
}

type (
	describe    struct{}
	describeAll struct{}
)

func captioned(d *action.Definition[clipping, captioning]) *action.Definition[clipping, captioning] {
	return d.RateLimit(rate.PerMinute(1)).Schema(func(in *captioning) []form.Component {
		return []form.Component{form.NewTextInput(&in.Text).Required()}
	})
}

func (describe) Definition(d *action.Definition[clipping, captioning]) *action.Definition[clipping, captioning] {
	return captioned(d)
}

func (describe) Authorize(context.Context, *staffer, *clipping) error { return nil }

func (describe) Handle(context.Context, *clipping, *staffer, captioning) (*action.Result, error) {
	return action.Success("Captioned."), nil
}

func (describeAll) Definition(d *action.Definition[clipping, captioning]) *action.Definition[clipping, captioning] {
	return captioned(d)
}

func (describeAll) Authorize(context.Context, *staffer, *clipping) error { return nil }

func (describeAll) Handle(context.Context, *clipping, *staffer, captioning) error { return nil }

func TestARunWithInvalidInputCountsAgainstTheActionsRateLimit(t *testing.T) {
	store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}}, versions: map[string]string{}}
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	panel := halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).
		Resources(clippingResource(store).WithoutCreatePage().WithoutViewPage().EditHeaderActions().
			RecordActions(action.NewRecordAction(describe{})).
			ToolbarActions(action.NewBulkAction(describeAll{})))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1}).Client
	for path, body := range map[string]func(text string) map[string]any{
		"/admin/clippings/hanoi.png/actions/describe": func(text string) map[string]any { return map[string]any{"text": text} },
		"/admin/clippings/bulk-actions/describe-all": func(text string) map[string]any {
			return map[string]any{"keys": []string{"hanoi.png"}, "input": map[string]any{"text": text}}
		},
	} {
		run := func(text string) *webtest.Response {
			return client.From("/admin/clippings").WithoutRedirects().PostJSON(path, body(text))
		}
		run("").AssertUnprocessable()
		run("The Old Quarter at dusk").AssertStatus(http.StatusTooManyRequests)
	}
}

func TestARateLimitedToastNeedsARateLimit(t *testing.T) {
	count := 0
	renderer := halogentest.NewFixtureRenderer()
	unlimited := func(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
		return d.RateLimitedNotificationFunc(func(time.Duration) action.Notification { return halogen.NewNotification("Later") })
	}
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).CustomPages(
		halogen.NewCustomPage(tallyPage{&count}).HeaderActions(action.NewPageAction(testEmail{new(int), unlimited})),
	)
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel}})
	if err == nil || !strings.Contains(err.Error(), "the test-email action has a RateLimitedNotificationFunc but no rate limit to go over: set its RateLimit") {
		t.Errorf("the boot error is %v", err)
	}
}
