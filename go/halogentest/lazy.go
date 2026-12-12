package halogentest

import (
	"encoding/json/v2"
	"testing"

	"go.laravel.com/webtest"
)

// LoadTable returns the list page that response holds with its records. A
// list whose table is lazily loaded paints without them and asks for its
// deferred props right after: LoadTable sends that partial reload, beside
// the resource prop that the table assertions read, and checks it against
// the contract. A list that holds its records already is returned as it is,
// so a test keeps working when its table stops loading lazily.
func LoadTable(t testing.TB, response *webtest.Response) *webtest.Response {
	t.Helper()
	p := listPage(t, response)
	if _, ok := p.Props["records"]; ok {
		return response
	}
	deferred, err := deferredProps(response)
	if err != nil {
		t.Fatalf("the list page's deferred props don't read: %v", err)
	}
	if len(deferred["default"]) == 0 {
		t.Fatal("expected the list page to defer its records, but it neither holds nor defers them")
	}
	loaded := response.ReloadOnly(append(deferred["default"], "resource")...)
	listPage(t, loaded)

	return loaded
}

// deferredProps returns the props that the page that response holds
// defers, by group.
func deferredProps(response *webtest.Response) (map[string][]string, error) {
	body := response.Body
	if response.Header.Get("X-Inertia") == "" {
		if found := pageScript.FindStringSubmatch(body); found != nil {
			body = found[1]
		}
	}
	var page struct {
		DeferredProps map[string][]string `json:"deferredProps"`
	}
	err := json.Unmarshal([]byte(body), &page, json.RejectUnknownMembers(false))

	return page.DeferredProps, err
}
