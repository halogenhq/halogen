package action

import (
	"context"
	"reflect"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

type clip struct {
	ID  int64  `json:"id"`
	URL string `json:"url"`
}

type editor struct{ canEdit bool }

func (editor) AuthIdentifier() string    { return "" }
func (editor) AuthPassword() string      { return "" }
func (editor) AuthRememberToken() string { return "" }

func TestAURLActionShowsToTheUsersWhomItsAbilityAllows(t *testing.T) {
	edits := func() auth.Ability[editor] {
		return func(_ context.Context, user *editor) error { return auth.Allow(user.canEdit) }
	}
	item, err := NewURLAction[clip]("Open clip").
		URLFunc(func(_ context.Context, c *clip) (string, error) { return c.URL, nil }).
		VisibleFor(edits).
		BindAction(bind.ActionTarget{Model: reflect.TypeFor[clip]()})
	if err != nil {
		t.Fatal(err)
	}
	record := &clip{ID: 1, URL: "https://example.com/clip"}
	if err := item.Action.Authorize(auth.WithUser(t.Context(), &editor{canEdit: true}), record); err != nil {
		t.Errorf("an editor doesn't see the action: %v", err)
	}
	if err := item.Action.Authorize(auth.WithUser(t.Context(), &editor{}), record); err == nil {
		t.Error("a user whom the ability denies sees the action")
	}
	_, err = NewURLAction[clip]("Open clip").
		URLFunc(func(_ context.Context, c *clip) (string, error) { return c.URL, nil }).
		VisibleFor(edits).
		BindAction(bind.ActionTarget{Model: reflect.TypeFor[clip](), User: reflect.TypeFor[comment]()})
	if want := "the open-clip action takes the user type action.editor, not the panel's, action.comment: write its functions over *action.comment"; err == nil || err.Error() != want {
		t.Errorf("an ability over another user binds with %v", err)
	}
}

func TestAURLActionsCatalogLabelReadsInTheRequestsLocale(t *testing.T) {
	words := i18n.NewCatalog("clips", "open").
		Messages("en", []byte(`{"open": "Open clip"}`)).
		Messages("vi", []byte(`{"open": "Mở đoạn phim"}`))
	item, err := NewURLAction[clip](words.Label("open")).
		URLFunc(func(_ context.Context, c *clip) (string, error) { return c.URL, nil }).
		BindAction(bind.ActionTarget{Model: reflect.TypeFor[clip]()})
	if err != nil {
		t.Fatal(err)
	}
	action := item.Action
	if action.Schema.Name != "open-clip" || action.Schema.Label != "Open clip" || action.LabelFunc(i18n.WithLocale(t.Context(), "vi")) != "Mở đoạn phim" {
		t.Errorf("the action is %+v", action.Schema)
	}
}

func TestAResourcesURLActionReadsItsURLAndBadgeForTheUser(t *testing.T) {
	item, err := NewResourceURLAction("Pending").Badge().
		URLFunc(func(_ context.Context, user *editor) (string, error) {
			if !user.canEdit {
				return "", nil
			}
			return "/admin/comments?filter[status]=pending", nil
		}).
		CountBadgeFunc(func(context.Context, *editor) (*schema.NavigationBadge, error) {
			return &schema.NavigationBadge{Label: "4"}, nil
		}).
		BindAction(bind.ActionTarget{User: reflect.TypeFor[editor]()})
	if err != nil {
		t.Fatal(err)
	}
	action := item.Action
	if action.Schema.Name != "pending" || action.Kind != bind.ActionURL || action.Schema.ResourceAction == nil || action.Schema.CountBadge == nil || action.CountBadge == nil {
		t.Fatalf("the action binds as %+v", action)
	}
	ctx := auth.WithUser(t.Context(), &editor{canEdit: true})
	if url, err := action.URL(ctx, nil); url != "/admin/comments?filter[status]=pending" || err != nil {
		t.Errorf("the action opens %q, %v", url, err)
	}
	if badge, err := action.CountBadge(ctx); badge == nil || badge.Label != "4" || err != nil {
		t.Errorf("the action's badge is %+v, %v", badge, err)
	}
	if _, err := NewResourceURLAction("Pending").URLFunc(func(context.Context, *comment) (string, error) { return "", nil }).
		BindAction(bind.ActionTarget{User: reflect.TypeFor[editor]()}); err == nil {
		t.Error("an action of another user type binds")
	}
}

func TestAResourcesURLActionReadsItsLabelFromACatalogInTheRequestsLocale(t *testing.T) {
	queue := i18n.NewCatalog("queue", "pending", "back").
		Messages("en", []byte(`{"pending": "Pending", "back": "Back to the queue"}`)).
		Messages("vi", []byte(`{"pending": "Chờ duyệt", "back": "Về hàng chờ"}`))
	item, err := NewResourceURLAction("Pending").Label(queue.Label("pending")).Tooltip(queue.Label("back")).
		URLFunc(func(context.Context, *editor) (string, error) { return "/admin/comments", nil }).
		BindAction(bind.ActionTarget{User: reflect.TypeFor[editor]()})
	if err != nil {
		t.Fatal(err)
	}
	action := item.Action
	vi := i18n.WithLocale(t.Context(), "vi")
	if action.Schema.Name != "pending" || action.LabelFunc == nil || action.LabelFunc(vi) != "Chờ duyệt" || action.Text(vi, "tooltip", "") != "Về hàng chờ" {
		t.Errorf("the action is named %s and reads %+v in vi", action.Schema.Name, action.Schema)
	}
}
