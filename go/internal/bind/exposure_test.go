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
	ID      int64  `json:"id"`
	Fee     int64  `json:"fee"`
	Tags    []tag  `json:"tags" model:"belongs_to_many"`
	Subject string `json:"subject"`
}

type tag struct {
	ID int64 `json:"id"`
}

func TestAnExcludedFieldIsAColumnOrARelationship(t *testing.T) {
	probe, p := NewProbe[issue]()
	columns, err := probe.Columns([]any{&p.Fee, &p.Tags, &p.Fee})
	if err != nil || !slices.Equal(columns, []string{"fee", "tags"}) {
		t.Errorf("the columns are %v, %v", columns, err)
	}
	if _, err := probe.Columns([]any{new(int64)}); err == nil {
		t.Error("a pointer outside the probe passes")
	}
}
