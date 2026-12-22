package action_test

import (
	"context"
	"reflect"
	"strings"
	"testing"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

type writer struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

type comment struct {
	ID       int64   `json:"id"`
	Body     string  `json:"body"`
	WriterID int64   `json:"writer_id"`
	Writer   *writer `json:"writer,omitzero" model:"belongs_to"`
}

type thread struct {
	ID       int64     `json:"id"`
	Comments []comment `json:"comments,omitzero" model:"has_many"`

	CommentsCount *int64 `json:"comments_count,omitzero" model:"count"`
}

type lock struct{}

func (lock) Definition(d *action.Definition[thread, struct{}]) *action.Definition[thread, struct{}] {
	return d.Content(func(th *thread) *entries.Infolist { return entries.New(entries.NewCountTextEntry(&th.Comments)) })
}

func (lock) Authorize(context.Context, *writer, *thread) error { return nil }

func (lock) Handle(context.Context, *thread, *writer, struct{}) (*action.Result, error) {
	return action.None(), nil
}

type approve struct {
	content func(c *comment) *entries.Infolist
}

func (a approve) Definition(d *action.Definition[comment, struct{}]) *action.Definition[comment, struct{}] {
	return d.Content(a.content)
}

func (approve) Authorize(context.Context, *writer, *comment) error { return nil }

func (approve) Handle(context.Context, *comment, *writer, struct{}) (*action.Result, error) {
	return action.None(), nil
}

type approveAll struct{ approve }

func (approveAll) Handle(context.Context, *comment, *writer, struct{}) error { return nil }

type tidy struct{}

func (tidy) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Content(func(*struct{}) *entries.Infolist { return entries.New() })
}

func (tidy) Authorize(context.Context, *writer) error { return nil }

func (tidy) Handle(context.Context, *writer, struct{}) (*action.Result, error) {
	return action.None(), nil
}

type quote struct{}

func (quote) Definition(d *action.Definition[comment, struct{}]) *action.Definition[comment, struct{}] {
	return d.Content(func(c *comment) *entries.Infolist { return entries.New(entries.NewTextEntry(&c.Body)) })
}

func (quote) Authorize(context.Context, *writer, *comment) error { return nil }

func (quote) Handle(context.Context, *form.State, *comment, *writer) (*action.Result, error) {
	return action.None(), nil
}

var target = bind.ActionTarget{Model: reflect.TypeFor[comment](), User: reflect.TypeFor[writer]()}

func TestARecordActionsModalShowsTheRecordsContent(t *testing.T) {
	item, err := action.NewRecordAction(approve{func(c *comment) *entries.Infolist {
		return entries.New(entries.NewTextEntry(&c.Body).HiddenLabel())
	}}).BindAction(target)
	if err != nil {
		t.Fatal(err)
	}

	bound := item.Action
	if bound.Content == nil || len(bound.Content.Entries) != 1 || bound.Content.Entries[0].Name != "body" {
		t.Fatalf("the modal's content is %+v", bound.Content)
	}
	if bound.Schema.ModalContent == nil || len(bound.Schema.ModalContent.Components) != 1 {
		t.Errorf("the action's schema shows the content %+v", bound.Schema.ModalContent)
	}
	if bound.Schema.RecordModal == nil || !*bound.Schema.RecordModal {
		t.Error("the page doesn't load the modal on its record")
	}
	if bound.Schema.ModalWidth != "2xl" {
		t.Errorf("the modal is %q wide", bound.Schema.ModalWidth)
	}
}

func TestAModalsContentLoadsWithTheRecordAlone(t *testing.T) {
	for want, content := range map[string]func(c *comment) *entries.Infolist{
		"so its body entry is in no lazy section": func(c *comment) *entries.Infolist {
			return entries.New(form.NewSection("Comment").Lazy().Schema(entries.NewTextEntry(&c.Body)))
		},
		"action's modal opens the files of its body entry": func(c *comment) *entries.Infolist {
			return entries.New(entries.NewFileEntry(&c.Body).Disk("local"))
		},
		"but its writer__name entry reads the writer relationship": func(c *comment) *entries.Infolist {
			return entries.New(entries.NewRelationshipTextEntry(&c.Writer, "name"))
		},
	} {
		if _, err := action.NewRecordAction(approve{content}).BindAction(target); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("want %q, got %v", want, err)
		}
	}
}

func TestAModalsContentCountsNoRelatedRecords(t *testing.T) {
	threads := bind.ActionTarget{Model: reflect.TypeFor[thread](), User: reflect.TypeFor[writer]()}
	want := "but its comments_count entry computes a value of related records"
	if _, err := action.NewRecordAction(lock{}).BindAction(threads); err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("want %q, got %v", want, err)
	}
}

func TestOnlyARecordActionsModalShowsContent(t *testing.T) {
	content := func(c *comment) *entries.Infolist { return entries.New(entries.NewTextEntry(&c.Body)) }
	_, bulk := action.NewBulkAction(approveAll{approve{content}}).BindAction(target)
	_, recordLess := action.NewResourceAction(tidy{}).BindAction(target)
	probe, _ := bind.NewProbe[comment]()
	_, formAction := action.NewFormAction(quote{}).BindFormAction(probe, nil)

	for want, err := range map[string]error{
		"the bulk action approve-all runs on the selected records, so its modal shows no one record's content":                                           bulk,
		"the tidy action runs on no record, so its modal shows no record's content":                                                                      recordLess,
		"the quote form action reads no record: its VisibleFunc, DisabledFunc, ModalHeadingFunc, ModalDescriptionFunc and Content are a record action's": formAction,
	} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("want %q, got %v", want, err)
		}
	}
}
