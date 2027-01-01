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
// TableRecordVersion returns, or nil to write at any version:
//
//	version := halogentest.TableRecordVersion(t, list, post.ID)
//	halogentest.UpdateColumn(editor.From("/admin/forge/posts"), record, "featured", true, version).AssertFound()
func UpdateColumn(browser *webtest.Client, record, name string, value any, version *schema.RecordVersion) *webtest.Response {
	named := anyVersion
	if version != nil {
		named = string(*version)
	}

	return browser.WithHeader("If-Match", named).PatchJSON(record+"/columns/"+url.PathEscape(name), map[string]any{"value": value})
}

// Reorder puts the records of the reorderable list at resource, such as
// /admin/forge/categories, in the order of keys, their route keys, as the
// list sends the order once the user drops a row:
//
//	halogentest.Reorder(editor.From("/admin/forge/categories"), "/admin/forge/categories", "releases", "news").AssertFound()
func Reorder(browser *webtest.Client, resource string, keys ...any) *webtest.Response {
	return browser.PostJSON(resource+"/reorderings", map[string]any{"keys": keyTexts(keys)})
}

// Move puts the record of key in the reorderable tree at resource, such as
// /admin/forge/categories, under the record of the key parent, or at the top
// for nil, before its sibling of the key before, or last for nil, as the list
// sends a move once the user drops a row, at any version of the record:
//
//	halogentest.Move(editor.From("/admin/forge/categories"), "/admin/forge/categories", "opinion", "news", nil).AssertFound()
func Move(browser *webtest.Client, resource string, key, parent, before any) *webtest.Response {
	place := func(key any) *string {
		if key == nil {
			return nil
		}
		return new(keyText(key))
	}

	return browser.PostJSON(resource+"/reorderings", map[string]any{"key": keyText(key), "parent": place(parent), "before": place(before), "version": anyVersion})
}

// TableRecordVersion returns the version of the record whose route key is
// key as response, a list page, carries it in its recordVersions, which a
// cell's write names, failing t when the list carries none.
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
