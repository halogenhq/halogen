package halogen

import (
	"context"
	"encoding/json/jsontext"
	"net/http"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func TestADeniedFormActionShowsItsDenialOnlyWhereItSaysSo(t *testing.T) {
	resource := stories(t, func(map[string]*bind.Input) {})
	denied := func(context.Context, any) error { return auth.Deny("Only editors fill notes.") }
	resource.actions.form = []bind.FormAction{
		{Schema: schema.FormAction{Action: schema.Action{Name: "fill"}}, Handle: nilHandle, Authorize: denied, Denied: bind.DeniedTooltip},
		{Schema: schema.FormAction{Action: schema.Action{Name: "clear"}}, Handle: nilHandle, Authorize: denied, Denied: bind.DeniedNotification},
		{Schema: schema.FormAction{Action: schema.Action{Name: "check"}}, Handle: nilHandle, Authorize: denied},
	}
	pages := &resourcePages[storyUser]{resource: resource}

	states, err := pages.formActionStates(submit(http.MethodGet, ""), schema.OperationCreate, nil)
	if err != nil {
		t.Fatal(err)
	}
	if fill := states["fill"]; fill.Disabled == nil || !*fill.Disabled || fill.Tooltip == nil || *fill.Tooltip != "Only editors fill notes." {
		t.Errorf("the denied fill action is %+v, not disabled with the denial as its tooltip", fill)
	}
	if clear := states["clear"]; clear.AuthorizationNotification == nil || *clear.AuthorizationNotification != "Only editors fill notes." {
		t.Errorf("the denied clear action is %+v, not shown with the denial as its toast", clear)
	}
	if check, ok := states["check"]; ok {
		t.Errorf("the denied check action shows as %+v", check)
	}
}

func nilHandle(context.Context, schema.Operation, map[string]jsontext.Value) (schema.FormStatePatch, *bind.Result, error) {
	return schema.FormStatePatch{}, nil, nil
}
