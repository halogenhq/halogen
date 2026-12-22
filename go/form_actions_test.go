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
	plain := func(context.Context, any) error { return auth.Allow(false) }
	silent := func(context.Context) string { return "" }
	fallback := func(context.Context) string { return "Ask an editor." }
	resource.resolved.actions.form = []bind.FormAction{
		{Schema: schema.FormAction{Action: schema.Action{Name: "fill"}}, Handle: nilHandle, Authorize: denied, Denied: bind.DeniedTooltip, DeniedMessage: fallback},
		{Schema: schema.FormAction{Action: schema.Action{Name: "clear"}}, Handle: nilHandle, Authorize: denied, Denied: bind.DeniedNotification, DeniedMessage: silent},
		{Schema: schema.FormAction{Action: schema.Action{Name: "check"}}, Handle: nilHandle, Authorize: denied, DeniedMessage: silent},
		{Schema: schema.FormAction{Action: schema.Action{Name: "ask"}}, Handle: nilHandle, Authorize: plain, Denied: bind.DeniedTooltip, DeniedMessage: fallback},
		{Schema: schema.FormAction{Action: schema.Action{Name: "hide"}}, Handle: nilHandle, Authorize: plain, Denied: bind.DeniedTooltip, DeniedMessage: silent},
	}
	pages := &resourcePages{resource: resource}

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
	if ask := states["ask"]; ask.Tooltip == nil || *ask.Tooltip != "Ask an editor." {
		t.Errorf("the ask action, denied without a message, is %+v, not disabled with its own message as the tooltip", ask)
	}
	if hide, ok := states["hide"]; ok {
		t.Errorf("the hide action, denied without a message, shows as %+v", hide)
	}
}

func nilHandle(context.Context, schema.Operation, map[string]jsontext.Value) (schema.FormStatePatch, *bind.Result, error) {
	return schema.FormStatePatch{}, nil, nil
}
