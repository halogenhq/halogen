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
	"go.laravel.com/web"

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
	parent := &bind.Action{Prepare: func(req *web.Request) (any, error) {
		input, err := req.Bind[map[string]string]()
		if err != nil {
			return nil, err
		}
		return input["published_at"], cache.Put(req, "halogen.footer-test", true, time.Minute)
	}}
	var filled any
	footer := &bind.Action{Parent: parent, FooterModal: func(_ context.Context, _ any, input any) (schema.ActionModal, error) {
		filled = input
		return schema.ActionModal{}, nil
	}}

	if _, err := (&resourcePages[storyUser]{}).footerModal(r, footer, nil); err != nil {
		t.Fatal(err)
	}
	if filled != "2027-01-04T09:00:00Z" {
		t.Errorf("the footer's modal starts from %v", filled)
	}
}
