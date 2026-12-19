package admin

import (
	"context"
	"net/http"
	"strings"
	"time"

	"go.laravel.com/httpclient"
	"go.laravel.com/rate"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// TestStream checks that an online meetup's stream answers at its address
// before the organiser shares it, from the notice about the recording, and
// says whether it does. It changes nothing.
type TestStream struct{}

// Definition allows ten checks a minute.
func (TestStream) Definition(d *action.Definition[models.Meetup, struct{}]) *action.Definition[models.Meetup, struct{}] {
	return d.Label(newsroom.Words.Label("meetups.test_stream")).RateLimit(rate.PerMinute(10))
}

// Authorize admits the staff who may create the meetup, or edit it.
func (TestStream) Authorize(ctx context.Context, user *models.User, meetup *models.Meetup) error {
	if meetup == nil {
		return policies.CreateMeetup()(ctx, user)
	}

	return policies.UpdateMeetup(meetup)(ctx, user)
}

// Handle asks the stream's address for its headers, and refuses a form that
// holds no HTTPS address.
func (TestStream) Handle(ctx context.Context, state *form.State, m *models.Meetup, _ *models.User) (*action.Result, error) {
	url, _ := state.Get(&m.StreamURL)
	if url == nil || !strings.HasPrefix(*url, "https://") {
		return nil, web.Errorf(http.StatusUnprocessableEntity, "%s", newsroom.Words.Message(ctx, "meetups.stream_address_first"))
	}
	response, err := httpclient.Timeout(5*time.Second).Head(ctx, *url)
	if err != nil || !response.Successful() {
		return action.Notify(halogen.NewNotification(newsroom.Words.Message(ctx, "meetups.stream_silent")).Status(schema.StatusWarning)), nil
	}

	return action.Notify(halogen.NewNotification(newsroom.Words.Message(ctx, "meetups.stream_answers")).Status(schema.StatusSuccess)), nil
}
