package halogen

import (
	"context"
	"net/http"
	"net/http/httptest"
	"net/url"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/cache"
	"go.laravel.com/laraveltest"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func TestAFooterModalValidatesItsParentsInputWithTheApplicationsServices(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	query := url.Values{"input": {`{"published_at":"2027-01-04T09:00:00Z"}`}}.Encode()
	r := web.NewRequest(httptest.NewRequest(http.MethodGet, "/admin/posts/5/actions/publish/footer-actions/schedule-post?"+query, nil)).
		WithContext(client.Context())
	// The parent's rules, such as a relationship's existence, reach the
	// application's database and cache.
	probe, in := bind.NewProbe[publication]()
	bound, err := form.New(form.NewTextInput(&in.PublishedAt).Rules(cached{})).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	parent := &bind.Action{Inputs: bound.Inputs, NewInput: func() any { return new(publication) }}
	var filled any
	footer := &bind.Action{Parent: parent, FooterModal: func(_ context.Context, _ any, input any) (schema.ActionModal, error) {
		filled = input
		return schema.ActionModal{}, nil
	}}

	if _, err := (&resourcePages{}).footerModal(r, footer, nil); err != nil {
		t.Fatal(err)
	}
	if filled != (publication{PublishedAt: "2027-01-04T09:00:00Z"}) {
		t.Errorf("the footer's modal starts from %v", filled)
	}
}

type publication struct {
	PublishedAt string `json:"published_at"`
}

// cached is a rule that reaches the application's cache.
type cached struct{}

func (cached) Validate(ctx context.Context, _ validation.Field) error {
	return cache.Put(ctx, "halogen.footer-test", true, time.Minute)
}
