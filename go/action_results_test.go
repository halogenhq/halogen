package halogen

import (
	"context"
	"testing"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func TestARunThatDidPartOfItsWorkShowsAWarningThatListsItsSteps(t *testing.T) {
	panel := &Panel[storyUser]{}
	if problems := panel.languages.boot(); len(problems) > 0 {
		t.Fatal(problems)
	}
	ctx := i18n.WithLocale(context.Background(), i18n.English)
	partial := &bind.Partial{
		Completed:  []bind.Step{{Label: "Emailed the readers"}},
		Incomplete: []bind.Step{{Label: "Posted to the partner feed", Reason: "The feed is down"}},
	}

	body := "Issue 12."
	toast := panel.toastOf(ctx, &bind.Result{Notification: &schema.Notification{Title: "Issue sent.", Body: &body, Status: StatusSuccess}, Partial: partial}).Toast()
	if toast.Title != "Issue sent." || toast.Status != StatusWarning || toast.Body == nil ||
		*toast.Body != "Issue 12. Done: Emailed the readers. Not done: Posted to the partner feed (The feed is down)." {
		t.Errorf("the toast is %+v, %v", toast, toast.Body)
	}

	toast = panel.toastOf(ctx, &bind.Result{Partial: &bind.Partial{Incomplete: partial.Incomplete}}).Toast()
	if toast.Title != "Done in part" || *toast.Body != "Not done: Posted to the partner feed (The feed is down)." {
		t.Errorf("the panel's toast is %+v, %v", toast, *toast.Body)
	}

	if panel.toastOf(ctx, &bind.Result{Notification: &schema.Notification{Title: "Published."}}) != nil {
		t.Error("a run that did all its work shows the panel's toast")
	}
}
