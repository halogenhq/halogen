package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"maps"
	"net/http"
	"testing"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// It reads what it was given, and sets and changes every field.
func fillNote(read *map[string]jsontext.Value) func(context.Context, bind.FormState) (schema.FormStatePatch, error) {
	return func(_ context.Context, held bind.FormState) (schema.FormStatePatch, error) {
		*read = held.Values
		return schema.FormStatePatch{
			State: map[string]jsontext.Value{"note": jsontext.Value(`"Filled"`), "published": jsontext.Value(`true`)},
			Fields: map[string]schema.FieldPatch{
				"note":         {Required: new(true)},
				"published_at": {Hidden: new(true)},
			},
		}, nil
	}
}

func TestALiveFieldsHookReadsAndChangesOnlyWhatTheUserMaySeeAndChange(t *testing.T) {
	var read map[string]jsontext.Value
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["title"].StateUpdated = fillNote(&read)
		inputs["published"].EditableFor = deny
		inputs["published_at"].VisibleFor = deny
	})
	state := map[string]jsontext.Value{"title": jsontext.Value(`"Rust"`), "published_at": jsontext.Value(`"2026-01-01"`), "unknown": jsontext.Value(`1`)}

	patch, err := updateState(t.Context(), resource.resolved.inputs, schema.OperationCreate, "title", state)
	if err != nil {
		t.Fatal(err)
	}
	if _, ok := read["published_at"]; ok || len(read) != 1 {
		t.Errorf("the hook reads %v, not the title alone", read)
	}
	got, err := json.Marshal(patch)
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"fields":{"note":{"required":true}},"state":{"note":"Filled"}}`; string(got) != want {
		t.Errorf("the patch is %s, not %s", got, want)
	}
}

func TestALiveFieldThatThePageDoesntShowOrThatTheUserMayNotChangeIsRefused(t *testing.T) {
	var read map[string]jsontext.Value
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["title"].StateUpdated = fillNote(&read)
		inputs["title"].HiddenOn = []schema.Operation{schema.OperationEdit}
		inputs["note"].StateUpdated = fillNote(&read)
		inputs["note"].EditableFor = deny
	})
	for _, refused := range []struct {
		field     string
		operation schema.Operation
		status    int
	}{
		{"title", schema.OperationEdit, http.StatusNotFound},
		{"published", schema.OperationCreate, http.StatusNotFound},
		{"missing", schema.OperationCreate, http.StatusNotFound},
		{"note", schema.OperationCreate, http.StatusForbidden},
	} {
		_, err := updateState(t.Context(), resource.resolved.inputs, refused.operation, refused.field, nil)
		if status, ok := errors.AsType[*web.Error](err); !ok || status.Status != refused.status {
			t.Errorf("the %s field on %s answers %v, not %d", refused.field, refused.operation, err, refused.status)
		}
	}
}

func TestALiveFieldOfABlockRunsOverItsItemByItsPath(t *testing.T) {
	var read map[string]jsontext.Value
	title := bind.Input{Field: bind.Field{Column: "title"}, StateUpdated: func(_ context.Context, held bind.FormState) (schema.FormStatePatch, error) {
		read = held.Values
		return schema.FormStatePatch{
			State:  map[string]jsontext.Value{"summary": jsontext.Value(`"Filled"`)},
			Fields: map[string]schema.FieldPatch{"summary": {Required: new(true)}},
		}, nil
	}}
	summary := bind.Input{Field: bind.Field{Column: "summary"}}
	sections := bind.Input{Field: bind.Field{Column: "sections"}, Items: &bind.Items{Blocks: true, Kinds: []bind.ItemKind{
		{Block: "heading", Inputs: []bind.Input{{Field: bind.Field{Column: "content"}}}},
		{Block: "story", Inputs: []bind.Input{title, summary}},
	}}}
	state := map[string]jsontext.Value{"sections": jsontext.Value(`[{"type":"heading","data":{"content":"News"}},{"type":"story","data":{"title":"Rust 2026","summary":""}}]`)}

	patch, err := updateState(t.Context(), []bind.Input{sections}, schema.OperationCreate, "sections.1.data.title", state)
	if err != nil {
		t.Fatal(err)
	}
	if string(read["title"]) != `"Rust 2026"` {
		t.Errorf("the hook read %v, not its story's values", read)
	}
	got, err := json.Marshal(patch, json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"fields":{"sections.1.data.summary":{"required":true}},"state":{"sections.1.data.summary":"Filled"}}`; string(got) != want {
		t.Errorf("the patch is %s, not %s", got, want)
	}
	for _, field := range []string{"sections.0.data.title", "sections.7.data.title", "sections.1.title", "chapters.1.data.title"} {
		_, err := updateState(t.Context(), []bind.Input{sections}, schema.OperationCreate, field, state)
		if status, ok := errors.AsType[*web.Error](err); !ok || status.Status != http.StatusNotFound {
			t.Errorf("%s answers %v, not a 404", field, err)
		}
	}
}

func TestTheHookOfAListSetsTheFieldsOfItsItemsThatTheUserMayChange(t *testing.T) {
	both := []schema.Operation{schema.OperationCreate, schema.OperationEdit}
	set := jsontext.Value(`1`)
	item := []bind.Input{
		{Field: bind.Field{Column: "price"}},
		{Field: bind.Field{Column: "cost"}, VisibleFor: deny},
		{Field: bind.Field{Column: "discount"}, EditableFor: deny},
		{Field: bind.Field{Column: "note"}, HiddenOn: both, Unwritten: both},
		{Field: bind.Field{Column: "total"}, Unwritten: both, ReadOnlyOn: both},
	}
	inputs := []bind.Input{{
		Field: bind.Field{Column: "items"}, Items: &bind.Items{Kinds: []bind.ItemKind{{Inputs: item}}},
		StateUpdated: func(context.Context, bind.FormState) (schema.FormStatePatch, error) {
			patch := schema.FormStatePatch{State: map[string]jsontext.Value{}, Fields: map[string]schema.FieldPatch{}}
			for _, name := range []string{"price", "cost", "discount", "note", "total", "id"} {
				patch.State["items.0."+name] = set
				patch.Fields["items.0."+name] = schema.FieldPatch{Disabled: new(true)}
			}
			return patch, nil
		},
	}}
	state := map[string]jsontext.Value{"items": jsontext.Value(`[{"price":3}]`)}

	patch, err := updateState(t.Context(), inputs, schema.OperationCreate, "items", state)
	if err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(patch, json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"fields":{"items.0.discount":{"disabled":true},"items.0.price":{"disabled":true},"items.0.total":{"disabled":true}},"state":{"items.0.price":1,"items.0.total":1}}`; string(got) != want {
		t.Errorf("the patch is\n%s\nnot\n%s", got, want)
	}
}

func TestAHookAnswersNoFieldOfAnItemThatTheUserMayNotSee(t *testing.T) {
	set := func(state map[string]jsontext.Value) func(context.Context, bind.FormState) (schema.FormStatePatch, error) {
		return func(context.Context, bind.FormState) (schema.FormStatePatch, error) {
			return schema.FormStatePatch{State: maps.Clone(state), Fields: map[string]schema.FieldPatch{"cost": {Hidden: new(true)}}}, nil
		}
	}
	inputs := []bind.Input{
		{Field: bind.Field{Column: "title"}, StateUpdated: set(map[string]jsontext.Value{
			"items": jsontext.Value(`[{"price":10,"cost":5}]`), "cost": jsontext.Value(`5`),
			"items.0.parts": jsontext.Value(`[{"name":"Lens","cost":5}]`),
		})},
		{Field: bind.Field{Column: "cost"}, VisibleFor: deny, ReadOnlyOn: []schema.Operation{schema.OperationCreate}},
		{Field: bind.Field{Column: "items"}, Items: &bind.Items{Kinds: []bind.ItemKind{{Inputs: []bind.Input{
			{Field: bind.Field{Column: "product"}, StateUpdated: set(map[string]jsontext.Value{
				"price": jsontext.Value(`10`), "cost": jsontext.Value(`5`),
			})},
			{Field: bind.Field{Column: "price"}},
			{Field: bind.Field{Column: "cost"}, VisibleFor: deny},
			{Field: bind.Field{Column: "parts"}, Items: &bind.Items{Kinds: []bind.ItemKind{{Inputs: []bind.Input{
				{Field: bind.Field{Column: "name"}},
				{Field: bind.Field{Column: "cost"}, VisibleFor: deny},
			}}}}},
		}}}}},
	}
	state := map[string]jsontext.Value{"items": jsontext.Value(`[{"product":1}]`)}
	for field, want := range map[string]string{
		"title":           `{"state":{"items":[{"price":10}],"items.0.parts":[{"name":"Lens"}]}}`,
		"items.0.product": `{"state":{"items.0.price":10}}`,
	} {
		patch, err := updateState(t.Context(), inputs, schema.OperationCreate, field, state)
		if err != nil {
			t.Fatal(err)
		}
		got, err := json.Marshal(patch, json.Deterministic(true))
		if err != nil {
			t.Fatal(err)
		}
		if string(got) != want {
			t.Errorf("the patch of %s is %s, not %s", field, got, want)
		}
	}
}

func TestTheHookOfAListRunsAfterThatOfAFieldInItsItems(t *testing.T) {
	var read map[string]jsontext.Value
	set := func(column string, value jsontext.Value) func(context.Context, bind.FormState) (schema.FormStatePatch, error) {
		return func(_ context.Context, held bind.FormState) (schema.FormStatePatch, error) {
			read = held.Values
			return schema.FormStatePatch{State: map[string]jsontext.Value{column: value}}, nil
		}
	}
	both := []schema.Operation{schema.OperationCreate, schema.OperationEdit}
	inputs := []bind.Input{
		{Field: bind.Field{Column: "items"}, StateUpdated: set("total", jsontext.Value(`30`)), Items: &bind.Items{Kinds: []bind.ItemKind{{Inputs: []bind.Input{
			{Field: bind.Field{Column: "product"}, StateUpdated: set("price", jsontext.Value(`10`))},
			{Field: bind.Field{Column: "price"}},
			{Field: bind.Field{Column: "cost"}, VisibleFor: deny},
		}}}}},
		{Field: bind.Field{Column: "total"}, Unwritten: both, ReadOnlyOn: both},
	}
	state := map[string]jsontext.Value{"items": jsontext.Value(`[{"product":1,"price":""},{"product":2,"price":20,"cost":5}]`)}

	patch, err := updateState(t.Context(), inputs, schema.OperationCreate, "items.0.product", state)
	if err != nil {
		t.Fatal(err)
	}
	if want := `[{"price":10,"product":1},{"price":20,"product":2}]`; string(read["items"]) != want {
		t.Errorf("the list's hook reads %s, not %s", read["items"], want)
	}
	got, err := json.Marshal(patch, json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"state":{"items.0.price":10,"total":30}}`; string(got) != want {
		t.Errorf("the patch is %s, not %s", got, want)
	}

	inputs[1].EditableFor = deny
	patch, err = updateState(t.Context(), inputs, schema.OperationCreate, "items", state)
	if err != nil {
		t.Fatal(err)
	}
	if len(patch.State) != 0 {
		t.Errorf("the hook sets %v, a field that the user may not change", patch.State)
	}
}

func TestTheHookOfAListMovesWhatTheHookOfItsItemSet(t *testing.T) {
	answer := func(patch schema.FormStatePatch, read *map[string]jsontext.Value) func(context.Context, bind.FormState) (schema.FormStatePatch, error) {
		return func(_ context.Context, held bind.FormState) (schema.FormStatePatch, error) {
			*read = held.Values
			return schema.FormStatePatch{State: maps.Clone(patch.State), Fields: maps.Clone(patch.Fields), Items: maps.Clone(patch.Items)}, nil
		}
	}
	var ofItem, ofList, around map[string]jsontext.Value
	part := bind.Input{Field: bind.Field{Column: "name"}, Default: jsontext.Value(`"Lens"`)}
	item := []bind.Input{
		{Field: bind.Field{Column: "product"}, StateUpdated: answer(schema.FormStatePatch{
			State:  map[string]jsontext.Value{"price": jsontext.Value(`10`), "parts.1.name": jsontext.Value(`"Cap"`)},
			Fields: map[string]schema.FieldPatch{"price": {Disabled: new(true)}},
			Items:  map[string][]*int{"parts": {new(0), nil}},
		}, &ofItem)},
		{Field: bind.Field{Column: "price"}, Default: jsontext.Value(`1`)},
		{Field: bind.Field{Column: "parts"}, Items: &bind.Items{Kinds: []bind.ItemKind{{Inputs: []bind.Input{part}}}}},
	}
	list := bind.Input{Field: bind.Field{Column: "items"}, Items: &bind.Items{Kinds: []bind.ItemKind{{Inputs: item}}}, StateUpdated: answer(schema.FormStatePatch{
		State:  map[string]jsontext.Value{"items.1.price": jsontext.Value(`7`)},
		Fields: map[string]schema.FieldPatch{"items.0.price": {Required: new(true)}},
		Items:  map[string][]*int{"items": {new(1), nil}, "items.0.parts": {new(1)}},
	}, &ofList)}
	order := bind.Input{Field: bind.Field{Column: "order"}, Items: &bind.Items{One: true, Kinds: []bind.ItemKind{{Inputs: []bind.Input{list}}}}, StateUpdated: answer(schema.FormStatePatch{}, &around)}
	state := map[string]jsontext.Value{"order": jsontext.Value(`{"items":[{"product":1},{"product":2,"parts":[{"name":"Body"}]}]}`)}

	patch, err := updateState(t.Context(), []bind.Input{order}, schema.OperationCreate, "order.items.1.product", state)
	if err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(patch, json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"fields":{"order.items.0.price":{"disabled":true,"required":true}},"items":{"order.items":[1,null],"order.items.0.parts":[null]},"state":{"order.items.0.parts.0.name":"Cap","order.items.0.price":10,"order.items.1.price":7}}`; string(got) != want {
		t.Errorf("the patch is\n%s\nnot\n%s", got, want)
	}
	if want := `[{"product":1},{"parts":[{"name":"Body"},{"name":"Cap"}],"price":10,"product":2}]`; string(ofList["items"]) != want {
		t.Errorf("the list's hook reads %s, not %s", ofList["items"], want)
	}
	if want := `{"items":[{"parts":[{"name":"Cap"}],"price":10,"product":2},{"price":7}]}`; string(around["order"]) != want {
		t.Errorf("the hook around it reads %s, not %s", around["order"], want)
	}
}
