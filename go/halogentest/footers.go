package halogentest

import (
	"encoding/json/v2"
	"net/url"
	"testing"

	"go.laravel.com/webtest"
)

// FooterActionModal opens the modal of the footer action named footer in
// the modal of the record action named name, on the record whose route key
// is key, as the page at page loads it: from parent, the input that the
// parent's modal holds as the browser sends it, valid or not. The reload
// asks for JSON, as the renderer's does, so invalid input is a 422 with its
// fields' errors:
//
//	halogentest.FooterActionModal(t, editor, "/admin/posts", "publish", "schedule-post", 5, map[string]any{"published_at": at}).
//		AssertOK().AssertProp("actionModal.fill.publish_on", at)
func FooterActionModal(t testing.TB, browser *webtest.Client, page, name, footer string, key, parent any) *webtest.Response {
	t.Helper()
	input, err := json.Marshal(parent)
	if err != nil {
		t.Fatalf("the input of the %s action doesn't encode: %v", name, err)
	}
	query := url.Values{"action": {name + "." + footer}, "record": {keyText(key)}, "input": {string(input)}}

	return browser.WithHeader("Accept", "application/json").Get(page + "?" + query.Encode()).AssertOK().ReloadOnly("actionModal")
}

// CallFooterAction runs the footer action named footer in the modal of the
// record action named name, on the record whose page is at record, with
// input as its own modal's values, as its button in the parent's modal
// does. The run is under the footer action's own authorization.
func CallFooterAction(browser *webtest.Client, record, name, footer string, input any) *webtest.Response {
	return CallAction(browser, record, name+"."+footer, input)
}
