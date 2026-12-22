package action

import (
	"context"
	"reflect"
	"strings"
	"testing"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/schema"
)

type statement struct{}

func (statement) Definition(d *Definition[note, struct{}]) *Definition[note, struct{}] {
	return d.Downloads()
}

func (statement) Authorize(context.Context, *editor, *note) error { return nil }

func (statement) Handle(context.Context, *note, *editor, struct{}) error { return nil }

type statementOfAll struct{}

func (statementOfAll) Definition(d *Definition[struct{}, struct{}]) *Definition[struct{}, struct{}] {
	return d.Downloads()
}

func (statementOfAll) Authorize(context.Context, *editor) error { return nil }

func (statementOfAll) Handle(context.Context, *editor, struct{}) (*Result, error) { return None(), nil }

func TestOnlyARecordActionDownloads(t *testing.T) {
	target := bind.ActionTarget{Model: reflect.TypeFor[note](), User: reflect.TypeFor[editor]()}
	if _, err := NewBulkAction(statement{}).BindAction(target); err == nil || !strings.Contains(err.Error(), "the bulk action statement runs on the selected records: only a record action downloads") {
		t.Errorf("a bulk download binds with %v", err)
	}
	if _, err := NewResourceAction(statementOfAll{}).BindAction(target); err == nil || !strings.Contains(err.Error(), "the statement-of-all action runs on no record: only a record action downloads") {
		t.Errorf("a record-less download binds with %v", err)
	}
	probe, _ := bind.NewProbe[note]()
	downloading := clean{func(d *Definition[note, struct{}]) *Definition[note, struct{}] { return d.Downloads() }}
	if _, err := NewFormAction(downloading).BindFormAction(probe, nil); err == nil || !strings.Contains(err.Error(), "downloads no file") {
		t.Errorf("a form action's download binds with %v", err)
	}
}

func TestAPartialResultKeepsItsStepsInOrder(t *testing.T) {
	result := Partial([]*Step{NewStep("Emailed the readers")}, []*Step{NewStep("Posted to the partner feed").Reason("The feed is down")})
	if !result.IsPartial() || Success("Sent.").IsPartial() || None().IsPartial() {
		t.Error("IsPartial doesn't tell a partial run from a whole one")
	}
	bound := result.bound(t.Context())
	want := &bind.Partial{
		Completed:  []bind.Step{{Label: i18n.LabelOf("Emailed the readers")}},
		Incomplete: []bind.Step{{Label: i18n.LabelOf("Posted to the partner feed"), Reason: i18n.LabelOf("The feed is down")}},
	}
	if !reflect.DeepEqual(bound.Partial, want) || bound.Notification != nil {
		t.Errorf("the result is %+v", bound)
	}
}

func TestAResultLeadsWhereItsRedirectSays(t *testing.T) {
	for _, run := range []struct {
		result *Result
		url    string
		leads  bind.Leads
	}{
		{Success("Opened.").Redirect("/admin/posts/5/edit"), "/admin/posts/5/edit", bind.LeadsVisit},
		{Success("Paid.").RedirectExternal("https://pay.example/checkout/1"), "https://pay.example/checkout/1", bind.LeadsExternal},
		{Success("Exported.").Redirect("/admin/exports/1").OpenInNewTab(), "/admin/exports/1", bind.LeadsNewTab},
		{Success("Opened.").RedirectExternal("https://forge.example").OpenInNewTab(), "https://forge.example", bind.LeadsNewTab},
		// With no redirect, the page stays: there is no URL to open.
		{Success("Done.").OpenInNewTab(), "", bind.LeadsVisit},
	} {
		if bound := run.result.bound(t.Context()); bound.Redirect != run.url || bound.Leads != run.leads {
			t.Errorf("the result leads to %q as %d, not %q as %d", bound.Redirect, bound.Leads, run.url, run.leads)
		}
	}
}

func TestAResultCarriesItsDataAsJSON(t *testing.T) {
	result := Success("Published.").Data(map[string]string{"published_at": "2026-12-12T09:00:00Z"})
	bound := result.bound(t.Context())
	if string(bound.Data) != `{"published_at":"2026-12-12T09:00:00Z"}` || bound.DataErr != nil {
		t.Errorf("the data is %s, %v", bound.Data, bound.DataErr)
	}
	if value, err := result.DataValue(); string(value) != `{"published_at":"2026-12-12T09:00:00Z"}` || err != nil {
		t.Errorf("the data reads %s, %v", value, err)
	}
	if value, err := None().DataValue(); value != nil || err != nil {
		t.Errorf("a result without data reads %s, %v", value, err)
	}
	broken := None().Data(func() {})
	if bound := broken.bound(t.Context()); bound.DataErr == nil || bound.Data != nil {
		t.Errorf("a function's data encodes as %s", bound.Data)
	}
	if value, err := broken.DataValue(); value != nil || err == nil {
		t.Errorf("a function's data reads %s, %v", value, err)
	}
}

type toast struct{ title string }

func (t *toast) Toast(context.Context) schema.Notification {
	return schema.Notification{Title: t.title}
}

func TestANilNotificationShowsNoToast(t *testing.T) {
	var unset *toast
	for name, result := range map[string]*Result{"nil": Notify(nil), "a nil pointer": Notify(unset), "None": None()} {
		if bound := result.bound(t.Context()); bound.Notification != nil {
			t.Errorf("%s shows the toast %+v", name, bound.Notification)
		}
	}
	if bound := Notify(&toast{title: "Published."}).bound(t.Context()); bound.Notification == nil || bound.Notification.Title != "Published." {
		t.Errorf("a notification shows %+v", bound.Notification)
	}
}

type worded map[string]string

func (w worded) Toast(ctx context.Context) schema.Notification {
	return schema.Notification{Title: w[i18n.Locale(ctx)]}
}

func TestANotificationReadsInTheLocaleOfTheRunsRequest(t *testing.T) {
	published := Notify(worded{"en": "Published.", "vi": "Đã xuất bản."})
	if bound := published.bound(langtest.Words{}.In(t, "vi")); bound.Notification == nil || bound.Notification.Title != "Đã xuất bản." {
		t.Errorf("a run in vi shows %+v", bound.Notification)
	}
	if bound := published.bound(t.Context()); bound.Notification == nil || bound.Notification.Title != "Published." {
		t.Errorf("a run in en shows %+v", bound.Notification)
	}
}
