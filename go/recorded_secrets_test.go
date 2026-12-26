package halogen

import (
	"encoding/json/jsontext"
	"reflect"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

type gatewaySecrets struct {
	Name string                 `json:"name"`
	Keys map[string]form.Secret `json:"keys"`
}

func TestARecordedListIsMaskedWhereverItHoldsAPassword(t *testing.T) {
	list := func(name string, inputs ...bind.Input) bind.Input {
		return bind.Input{Field: bind.Field{Column: name}, Items: &bind.Items{Kinds: []bind.ItemKind{{Inputs: inputs}}}}
	}
	name := bind.Input{Field: bind.Field{Column: "name"}}
	token := bind.Input{Field: bind.Field{Column: "token"}, Password: true}
	blocks := list("blocks", name)
	blocks.Items.Blocks = true
	blocks.Items.Kinds = append(blocks.Items.Kinds, bind.ItemKind{Block: "gateway", Inputs: []bind.Input{token}})
	related := list("related", name, token)
	related.Children = &bind.Children{Relation: bind.Relation{Kind: "has_many"}}
	relatedLists := list("related_lists", list("gateways", token))
	relatedLists.Children = related.Children
	joinRow := list("join_row", name, token)
	joinRow.Items.One = true

	for label, c := range map[string]struct {
		input            bind.Input
		old, current     string
		oldTo, currentTo string
	}{
		"a password":                     {token, `null`, `"new"`, `null`, `"[redacted]"`},
		"a list without one":             {list("plain", name), `[{"name":"a"}]`, `[{"name":"b"}]`, `[{"name":"a"}]`, `[{"name":"b"}]`},
		"a list":                         {list("gateways", name, token), `[{"token":"old"}]`, `[{"token":"new"}]`, `"[redacted]"`, `"[redacted]"`},
		"a list in a list":               {list("regions", list("gateways", token)), `null`, `[{"gateways":[{"token":"new"}]}]`, `null`, `"[redacted]"`},
		"a builder's block":              {blocks, `[]`, `[{"type":"gateway","data":{"token":"new"}}]`, `"[redacted]"`, `"[redacted]"`},
		"a secret without a field":       {bind.Input{Field: bind.Field{Column: "gateway", Type: reflect.TypeFor[*gatewaySecrets]()}}, `null`, `{"keys":{"eu":"new"}}`, `null`, `"[redacted]"`},
		"related records without theirs": {related, `[{"id":1,"name":"a"}]`, `[{"id":1,"name":"b"}]`, `[{"id":1,"name":"a"}]`, `[{"id":1,"name":"b"}]`},
		"a list of a related record":     {relatedLists, `[]`, `[{"id":1,"gateways":[{"token":"new"}]}]`, `"[redacted]"`, `"[redacted]"`},
		"a join row":                     {joinRow, `{"name":"a","token":"old"}`, `{"name":"b","token":"new"}`, `{"name":"a","token":"[redacted]"}`, `{"name":"b","token":"[redacted]"}`},
		"a join row that keeps it":       {joinRow, `{"name":"a","token":"old"}`, `{"name":"b","token":"old"}`, `{"name":"a"}`, `{"name":"b"}`},
	} {
		changes := []FieldChange{{Field: c.input.Field.Column, Old: jsontext.Value(c.old), New: jsontext.Value(c.current)}}
		want := []FieldChange{{Field: c.input.Field.Column, Old: jsontext.Value(c.oldTo), New: jsontext.Value(c.currentTo)}}
		once := recordedChanges([]bind.Input{c.input}, changes)
		if !reflect.DeepEqual(once, want) {
			t.Errorf("%+v reads %+v, want %+v", label, once, want)
		}
		if again := recordedChanges([]bind.Input{c.input}, once); !reflect.DeepEqual(again, want) {
			t.Errorf("%+v read again is %+v, want %+v", label, again, want)
		}
	}
}
