package bind_test

import (
	"context"
	"encoding/json/v2"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func TestAnInfolistLeavesOutWhatItsAbilitiesHideAndTheLayoutsThatItEmpties(t *testing.T) {
	allow := func(allowed bool) *bind.Ability {
		return &bind.Ability{Allows: func(context.Context) (bool, error) { return allowed, nil }}
	}
	var declared schema.Infolist
	if err := json.Unmarshal([]byte(`{"components":[
		{"component":"TextEntry","name":"title"},
		{"component":"TextEntry","name":"fee"},
		{"component":"Section","heading":"Payment","children":[{"component":"TextEntry","name":"invoice"}]},
		{"component":"Section","heading":"Moderation","children":[{"component":"TextEntry","name":"notes"}]}
	]}`), &declared); err != nil {
		t.Fatal(err)
	}
	infolist := func(allowed bool) *bind.Infolist {
		return &bind.Infolist{
			Schema:      declared,
			Entries:     []bind.Entry{{Name: "title"}, {Name: "fee", VisibleFor: allow(allowed)}, {Name: "invoice", VisibleFor: allow(allowed)}, {Name: "notes"}},
			Adjustments: []bind.Adjustment{{Path: []int{3}, VisibleFor: allow(allowed)}},
		}
	}

	for allowed, want := range map[bool]string{
		false: `[{"component":"TextEntry","name":"title"}]`,
		true: `[{"component":"TextEntry","name":"title"},{"component":"TextEntry","name":"fee"},` +
			`{"component":"Section","heading":"Payment","children":[{"component":"TextEntry","name":"invoice"}]},` +
			`{"component":"Section","heading":"Moderation","children":[{"component":"TextEntry","name":"notes"}]}]`,
	} {
		access, err := bind.ResolveInfolistAccess(t.Context(), infolist(allowed))
		if err != nil {
			t.Fatal(err)
		}
		shown, err := access.Infolist(declared)
		if err != nil {
			t.Fatal(err)
		}
		got, err := json.Marshal(shown.Components)
		if err != nil {
			t.Fatal(err)
		}
		var a, b any
		if json.Unmarshal(got, &a) != nil || json.Unmarshal([]byte(want), &b) != nil || !equal(a, b) {
			t.Errorf("allowed=%v sees\n%s\nnot\n%s", allowed, got, want)
		}
	}
}
