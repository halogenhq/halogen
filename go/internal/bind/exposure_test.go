package bind

import (
	"reflect"
	"slices"
	"testing"

	"halogenhq.dev/halogen/ai"
)

type sendIssue[U any] struct{}

func TestReadsOpenEveryReadAndNothingElse(t *testing.T) {
	reads := Exposure{Reads: true}
	for kind := OperationDescribe; kind <= OperationBulkAction; kind++ {
		operation := Operation{Kind: kind, Action: "publish"}
		if reads.Allows(operation) != (operation.Scope() == ai.ScopeRead) {
			t.Errorf("reads answer operation %d with %t", kind, reads.Allows(operation))
		}
		if (Exposure{}).Allows(operation) {
			t.Errorf("a resource that opens nothing allows operation %d", kind)
		}
	}
}

func TestAnActionOpensByItsNameAndWhereItRuns(t *testing.T) {
	ref := ActionRefOf(reflect.TypeFor[sendIssue[int]]())
	exposure := Exposure{Actions: AddActionRef(AddActionRef(nil, ref), ref)}
	if len(exposure.Actions) != 1 || ref.Name != "send-issue" || !exposure.IsOpen() {
		t.Errorf("the exposure is %+v", exposure)
	}
	for operation, opens := range map[Operation]bool{
		{Kind: OperationDescribe}:                         true,
		{Kind: OperationAction, Action: "send-issue"}:     true,
		{Kind: OperationAction, Action: "publish"}:        false,
		{Kind: OperationBulkAction, Action: "send-issue"}: false,
		{Kind: OperationList}:                             false,
	} {
		if exposure.Allows(operation) != opens {
			t.Errorf("%+v is open: %t", operation, !opens)
		}
	}
}

func TestEachOperationNeedsItsScope(t *testing.T) {
	want := []ai.Scope{
		ai.ScopeRead, ai.ScopeRead, ai.ScopeRead, ai.ScopeRead, ai.ScopeWrite, ai.ScopeWrite, ai.ScopeDelete, ai.ScopeActions, ai.ScopeActions,
	}
	for kind, scope := range want {
		if got := (Operation{Kind: OperationKind(kind)}).Scope(); got != scope {
			t.Errorf("operation %d needs %s, not %s", kind, got, scope)
		}
	}
}

func TestAnotherOriginIsRefused(t *testing.T) {
	server := MCP{AllowedOrigins: []string{NormalizedOrigin("https://Claude.ai/")}}
	for origin, allowed := range map[string]bool{
		"https://forge.test": true, "https://FORGE.test/": true, "https://claude.ai": true,
		"https://evil.test": false, "http://forge.test": false, "https://forge.test.evil.test": false, "null": false, "": false,
	} {
		if server.Allows(origin, "https://forge.test/") != allowed {
			t.Errorf("%q passes: %t", origin, !allowed)
		}
	}
	if server.Allows("null", "null") {
		t.Error("an origin that the browser hides passes")
	}
}

type issue struct {
	ID       int64   `json:"id"`
	Fee      int64   `json:"fee"`
	EditorID int64   `json:"editor_id"`
	SentBy   int64   `json:"sent_by"`
	Editor   *editor `json:"editor,omitzero" model:"belongs_to"`
	Sender   *editor `json:"sender,omitzero" model:"belongs_to,foreign_key=sent_by"`
	Tags     []tag   `json:"tags" model:"belongs_to_many"`
	Subject  string  `json:"subject"`
}

type editor struct {
	ID int64 `json:"id"`
}

type tag struct {
	ID int64 `json:"id"`
}

func TestAFieldKeptOutIsAColumnOrARelationship(t *testing.T) {
	probe, p := NewProbe[issue]()
	kept, err := probe.KeptOut([]any{&p.Fee, &p.Tags, &p.Fee})
	if err != nil || !slices.Equal(kept.Fields, []string{"fee", "tags"}) {
		t.Errorf("the access keeps %+v out, %v", kept, err)
	}
	if _, err := probe.KeptOut([]any{new(int64)}); err == nil {
		t.Error("a pointer outside the probe passes")
	}
	if kept, err := probe.KeptOut(nil); kept != nil || err != nil || kept.Holds("fee") {
		t.Errorf("an access without WithoutFields keeps %+v out, %v", kept, err)
	}
}

func TestWhatShowsARelationshipLeavesWithItsForeignKey(t *testing.T) {
	probe, p := NewProbe[issue]()
	for name, test := range map[string]struct {
		fields      []any
		out, remain []string
	}{
		"a foreign key": {
			[]any{&p.EditorID},
			[]string{"editor_id", "editor", "editor.name", "editor__name", "editor_count", "editor_exists", "editor_sum_fee"},
			[]string{"editor_note", "sender", "sender_id", "sender__name", "tags_count", "fee"},
		},
		"a foreign key of another name": {[]any{&p.SentBy}, []string{"sent_by", "sender__name"}, []string{"editor__name"}},
		"a relationship":                {[]any{&p.Tags}, []string{"tags", "tags__name", "tags_count"}, []string{"editor__name"}},
		"another column":                {[]any{&p.Fee}, []string{"fee"}, []string{"editor_id", "editor__name"}},
	} {
		t.Run(name, func(t *testing.T) {
			kept, err := probe.KeptOut(test.fields)
			if err != nil {
				t.Fatal(err)
			}
			for _, name := range test.out {
				if !kept.Holds(name) {
					t.Errorf("%s reaches a client", name)
				}
			}
			for _, name := range test.remain {
				if kept.Holds(name) {
					t.Errorf("%s doesn't reach a client", name)
				}
			}
		})
	}
}
