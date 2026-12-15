package halogentest

import (
	"net/url"
	"testing"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/schema"
)

// UpdateColumn writes value to the column name of the record whose page is
// at record, such as /admin/forge/posts/12, as the list's editable cell
// does, from version, the record's version as the list showed it, which
// TableRecordVersion returns, or none for a resource without versions:
//
//	version := halogentest.TableRecordVersion(t, list, post.ID)
//	halogentest.UpdateColumn(editor.From("/admin/forge/posts"), record, "featured", true, version).AssertFound()
func UpdateColumn(browser *webtest.Client, record, name string, value any, version *schema.RecordVersion) *webtest.Response {
	body := map[string]any{"value": value}
	if version != nil {
		body["version"] = version
	}

	return browser.PatchJSON(record+"/columns/"+url.PathEscape(name), body)
}

// Reorder puts the records of the reorderable list at resource, such as
// /admin/forge/categories, in the order of keys, their route keys, as the
// list sends the order once the user drops a row:
//
//	halogentest.Reorder(editor.From("/admin/forge/categories"), "/admin/forge/categories", "releases", "news").AssertFound()
func Reorder(browser *webtest.Client, resource string, keys ...any) *webtest.Response {
	return browser.PostJSON(resource+"/reorderings", map[string]any{"keys": keyTexts(keys)})
}

// TableRecordVersion returns the version of the record whose route key is
// key as response, a list page, carries it in its recordVersions, which a
// cell's write sends back, failing t when the list carries none.
func TableRecordVersion(t testing.TB, response *webtest.Response, key any) *schema.RecordVersion {
	t.Helper()
	versions, ok := ReadPage[schema.ResourcesIndexProps](t, response).RecordVersions.Value()
	if !ok {
		t.Fatal("the list page has no record versions")
	}
	version, ok := versions[keyText(key)]
	if !ok {
		t.Fatalf("the list carries no version of the record %s", keyText(key))
	}

	return &version
}
