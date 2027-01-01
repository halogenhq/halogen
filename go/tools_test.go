package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"net/http"
	"regexp"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/tenant"
)

func toolNamed(t *testing.T, name string) aiTool {
	t.Helper()
	index := slices.IndexFunc(aiTools, func(tool aiTool) bool { return tool.name == name })
	if index < 0 {
		t.Fatalf("no tool is named %s", name)
	}

	return aiTools[index]
}

func TestEachToolDescribesWhatItTakesAndAnswers(t *testing.T) {
	wire := regexp.MustCompile(`^[A-Za-z0-9_.-]{1,128}$`)
	for _, tool := range aiTools {
		listed, err := tool.definition([]any{"posts"}, false)
		if err != nil {
			t.Fatalf("%s: %v", tool.name, err)
		}
		if !wire.MatchString(listed.Name) || listed.Title == "" || listed.Description == "" {
			t.Errorf("the tool is listed as %q, %q", listed.Name, listed.Title)
		}
		if listed.Input["type"] != "object" || listed.Input["additionalProperties"] != false || listed.Output["type"] != "object" {
			t.Errorf("%s takes %v and answers %v", tool.name, listed.Input, listed.Output)
		}
		properties, _ := listed.Input["properties"].(map[string]any)
		resource, named := properties["resource"].(map[string]any)
		if tool.name == searchRecords {
			if named {
				t.Error("search-records takes a resource")
			}
			continue
		}
		offered, _ := resource["enum"].([]any)
		want := []any{"posts"}
		if tool.name == describeResources || tool.name == runAction {
			want = append(want, nil)
		}
		if !slices.Equal(offered, want) {
			t.Errorf("%s offers the resources %v, not %v", tool.name, offered, want)
		}
		// The panel's own actions run on no resource, so a client that reaches no other has none to name.
		alone, err := tool.definition(nil, false)
		if err != nil {
			t.Fatal(err)
		}
		if properties, _ := alone.Input["properties"].(map[string]any); properties["resource"] != nil {
			t.Errorf("%s names a resource to a client that reaches none", tool.name)
		}
	}
}

func TestAToolBoundsItsArguments(t *testing.T) {
	for name, test := range map[string]struct {
		tool, arguments string
		refused         bool
	}{
		"a page":                           {listRecords, `{"resource": "posts", "per_page": 50}`, false},
		"a page past the longest":          {listRecords, `{"resource": "posts", "per_page": 51}`, true},
		"an empty page":                    {listRecords, `{"resource": "posts", "per_page": 0}`, true},
		"words past the longest":           {listRecords, `{"resource": "posts", "search": "` + strings.Repeat("a", 1001) + `"}`, true},
		"an argument of no tool":           {listRecords, `{"resource": "posts", "where": "1=1"}`, true},
		"no resource":                      {listRecords, `{}`, true},
		"a key that is a number":           {getRecord, `{"resource": "posts", "key": 7}`, false},
		"a key that is a fraction":         {getRecord, `{"resource": "posts", "key": 7.5}`, true},
		"a key that is an object":          {getRecord, `{"resource": "posts", "key": {"id": 7}}`, true},
		"an update without its version":    {updateRecord, `{"resource": "posts", "key": 7, "values": {}}`, true},
		"an update with its version":       {updateRecord, `{"resource": "posts", "key": 7, "version": 3, "values": {"title": "Hi"}}`, false},
		"words of no character":            {searchRecords, `{"query": ""}`, true},
		"a selection's words too long":     {runAction, `{"action": "publish", "selection": {"all": true, "search": "` + strings.Repeat("a", 1001) + `"}}`, true},
		"an action of the panel":           {runAction, `{"action": "purge-cache"}`, false},
		"no arguments, where none are due": {describeResources, ``, false},
		"a list in place of an object":     {describeResources, `[]`, true},
	} {
		t.Run(name, func(t *testing.T) {
			tool := toolNamed(t, test.tool)
			var err error
			switch tool.name {
			case listRecords:
				err = tool.read(jsontext.Value(test.arguments), &listArguments{})
			case getRecord:
				err = tool.read(jsontext.Value(test.arguments), &getArguments{})
			case updateRecord:
				err = tool.read(jsontext.Value(test.arguments), &updateArguments{})
			case searchRecords:
				err = tool.read(jsontext.Value(test.arguments), &searchArguments{})
			case runAction:
				err = tool.read(jsontext.Value(test.arguments), &runArguments{})
			default:
				err = tool.read(jsontext.Value(test.arguments), &describeArguments{})
			}
			refusal, refused := errors.AsType[*toolError](err)
			if err != nil && !refused {
				t.Fatal(err)
			}
			if refused != test.refused || refused && refusal.code != "invalid" {
				t.Errorf("the arguments are refused: %t, with %v", refused, err)
			}
		})
	}
}

func TestAToolHintsWhatItsCallMayDo(t *testing.T) {
	type hints struct{ readOnly, destructive, idempotent bool }
	for name, test := range map[string]struct {
		tool        string
		destructive bool
		want        hints
	}{
		"a read":                            {listRecords, false, hints{readOnly: true}},
		"an update":                         {updateRecord, false, hints{idempotent: true}},
		"a delete":                          {deleteRecord, false, hints{destructive: true, idempotent: true}},
		"an action that asks first":         {runAction, true, hints{destructive: true}},
		"actions that can all be undone":    {runAction, false, hints{}},
		"a read beside destructive actions": {getRecord, true, hints{readOnly: true}},
	} {
		listed, err := toolNamed(t, test.tool).definition([]any{"posts"}, test.destructive)
		if err != nil {
			t.Fatal(err)
		}
		if got := (hints{listed.ReadOnly, listed.Destructive, listed.Idempotent}); got != test.want {
			t.Errorf("%s hints %+v, not %+v", name, got, test.want)
		}
	}
}

func TestALongTextIsCutAtTwoThousandCharacters(t *testing.T) {
	encoded, err := json.Marshal(map[string]any{
		"body": strings.Repeat("é", longestText+5), "title": "Short", "stage": map[string]any{"value": "draft", "label": "Draft"},
		"fits": strings.Repeat("é", longestText), "notes": []string{strings.Repeat("a", longestText+1)},
		"key": jsontext.Value("9007199254740993"), strings.Repeat("n", longestText+1): true,
	})
	if err != nil {
		t.Fatal(err)
	}
	cut, err := truncated(encoded)
	if err != nil {
		t.Fatal(err)
	}
	var read struct {
		Body        shortened
		Title, Fits string
		Stage       map[string]string
		Notes       []shortened
		Key         jsontext.Value
		Rest        map[string]jsontext.Value `json:",embed"`
	}
	if err := json.Unmarshal(cut, &read, json.MatchCaseInsensitiveNames(true)); err != nil {
		t.Fatalf("%v: %s", err, cut)
	}
	if want := (shortened{strings.Repeat("é", longestText), true, longestText + 5}); read.Body != want {
		t.Errorf("the body is cut to %d characters of %d", len([]rune(read.Body.Text)), read.Body.Length)
	}
	if len(read.Notes) != 1 || read.Notes[0].Length != longestText+1 {
		t.Errorf("a list's text is cut to %+v", read.Notes)
	}
	if read.Title != "Short" || read.Stage["label"] != "Draft" || len([]rune(read.Fits)) != longestText || string(read.Key) != "9007199254740993" {
		t.Errorf("what fits reads %q, %v and %s", read.Title, read.Stage, read.Key)
	}
	if len(read.Rest) != 1 {
		t.Errorf("a long name was cut: %d members are left", len(read.Rest))
	}
}

func inProduction(t *testing.T) *web.Request {
	t.Helper()
	client := laraveltest.New(t, laravel.Options{}, laraveltest.Env(map[string]string{"APP_DEBUG": "false"}))

	return submit(http.MethodPost, "{}").WithContext(client.Context())
}

func TestAFailureOfThePanelsPathsIsTheToolErrorThatItAnswers(t *testing.T) {
	r := inProduction(t)
	refusal, ok := toolErrorOf(r, &web.InputError{Fields: validation.Errors{{Field: "title", Messages: []string{"The title is required."}}}})
	if !ok || refusal.code != "invalid" || refusal.message != "The input isn't valid: title." {
		t.Fatalf("invalid input answers %+v", refusal)
	}
	if answer, err := refusal.json(); err != nil ||
		string(answer) != `{"error":"invalid","message":"The input isn't valid: title.","fields":{"title":["The title is required."]}}` {
		t.Errorf("invalid input answers %s: %v", answer, err)
	}
	for status, code := range map[int]string{
		http.StatusForbidden: "forbidden", http.StatusNotAcceptable: "unsupported", http.StatusConflict: "refused", http.StatusGone: "expired_cursor",
		http.StatusUnprocessableEntity: "invalid", http.StatusLocked: "password_confirmation_required", http.StatusTooManyRequests: "rate_limited",
	} {
		refusal, ok := toolErrorOf(r, web.Errorf(status, "Sold out"))
		if !ok || refusal.code != code || refusal.message != "Sold out" {
			t.Errorf("a %d answers %+v", status, refusal)
		}
	}
	// A record that the user may not read and one that doesn't exist answer the same.
	if refusal, ok := toolErrorOf(r, web.Errorf(http.StatusNotFound, "Post 42 belongs to The Anvil")); !ok || refusal.code != "not_found" || strings.Contains(refusal.message, "Anvil") {
		t.Errorf("a 404 answers %+v", refusal)
	}
	if refusal, ok := toolErrorOf(r, errors.New("the stock_levels table is locked")); ok {
		t.Errorf("a server's own error is the tool's: %+v", refusal)
	}
}

func TestARunThatRequiresVersionsNamesTheOnesItLacks(t *testing.T) {
	for target, want := range map[runTarget]string{
		runsOnRecord:  "This action requires the record's `version`, as get-record gave it.",
		runsOnRecords: "has none for 8, 9.",
	} {
		refusal, ok := errors.AsType[*toolError](runRefused(target, &missingVersions{keys: []string{"8", "9"}}))
		if !ok || refusal.code != "invalid" || !strings.HasSuffix(refusal.message, want) {
			t.Errorf("a run on %s answers %v", target, refusal)
		}
	}
}

func TestARunsInputIsNamedByItsFields(t *testing.T) {
	refused := runRefused(runsOnRecord, &web.InputError{Fields: validation.Errors{{Field: "input.note", Messages: []string{"Too long."}}, {Field: "", Messages: []string{"Send an object."}}}})
	invalid, ok := errors.AsType[*web.InputError](refused)
	if !ok || len(invalid.Fields) != 2 || invalid.Fields[0].Field != "note" || invalid.Fields[1].Field != "input" {
		t.Errorf("the run's errors are %+v", refused)
	}
}

func TestASelectionIsItsKeysOrWhatItMatches(t *testing.T) {
	for name, test := range map[string]struct {
		asked   selectionArgument
		refused bool
	}{
		"keys":                      {selectionArgument{Keys: []recordKey{"1"}}, false},
		"all of a tab":              {selectionArgument{All: true, Tab: new("pending"), Except: []recordKey{"1"}}, false},
		"nothing":                   {selectionArgument{}, true},
		"keys and all":              {selectionArgument{Keys: []recordKey{"1"}, All: true}, true},
		"keys narrowed by a search": {selectionArgument{Keys: []recordKey{"1"}, Search: new("spam")}, true},
	} {
		if _, err := test.asked.selection(); (err != nil) != test.refused {
			t.Errorf("%s: %v", name, err)
		}
	}
}

func TestAStoresRecordsAreOutOfReachOnlyOutsideATenant(t *testing.T) {
	ctx := laraveltest.New(t, laravel.Options{}).Context()
	panel := &panel{resources: []*resource{{}}}
	if found := panel.reachable(ctx); len(found) != 1 {
		t.Errorf("a panel without tenants serves %d of its resources", len(found))
	}

	panel.tenancy = &tenants[discussant]{}
	if found := panel.reachable(ctx); len(found) != 0 {
		t.Errorf("a panel with tenants serves %d resources outside them", len(found))
	}
	if found := panel.reachable(tenant.With(ctx, tenant.Current{Segment: "forge"}, tenant.Routing{})); len(found) != 1 {
		t.Errorf("a tenant has %d of its resources", len(found))
	}
}

func TestAnAnswerCountsItsRecordsByWhatItLists(t *testing.T) {
	for answer, count := range map[string]int{
		`{"resource":"posts","records":[{},{}],"count":40}`:                       2,
		`{"results":[{},{},{}]}`:                                                  3,
		`{"resource":"posts","outcomes":[{"key":"1"}],"data":null}`:               1,
		`{"resource":"posts","queued":true,"records":250}`:                        250,
		`{"resource":"posts","key":"1","field":"body","value":[1,2]}`:             1,
		`{"parts":[{"figures":[{}]},{"records":[{},{}]},{"record":{"key":"1"}}]}`: 3,
		`{"resources":[{}],"panelActions":[]}`:                                    0,
	} {
		if got := recordsIn(jsontext.Value(answer)); got != count {
			t.Errorf("%s holds %d records, not %d", answer, got, count)
		}
	}
}

func TestListRecordsSaysHowToCountWithoutReadingEveryRecord(t *testing.T) {
	for _, tool := range aiTools {
		if tool.name == listRecords && !strings.Contains(tool.description, "ask for one with `per_page` 1 and read `count`") {
			t.Errorf("list-records says nothing of counting: %s", tool.description)
		}
	}
}
