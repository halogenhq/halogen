package halogentest

import (
	"encoding/json/v2"
	"slices"
	"testing"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/schema"
)

// twoPosts returns the contract's list page of the posts with two of the 12 that it matches, 58
// and 2: the user may update 58 and only view 2, publish 58 and see Publish disabled on 2,
// delete 58 with the toolbar, and feature 58 and not 2 in its cell.
func twoPosts(t *testing.T) *webtest.Response {
	t.Helper()
	response := postsList(t)
	var page map[string]any
	if err := json.Unmarshal([]byte(response.Body), &page); err != nil {
		t.Fatal(err)
	}
	props := page["props"].(map[string]any)
	props["resource"].(map[string]any)["recordRouteKeyName"] = "id"
	records := props["records"].(map[string]any)
	records["data"] = []any{
		map[string]any{"id": 58, "title": "Rust in production", schema.CellStates: map[string]any{"category_id": map[string]any{"label": "News"}}},
		map[string]any{"id": 2, "title": "Components at the edge", schema.CellStates: map[string]any{"featured": map[string]any{"disabled": true}}},
	}
	records["total"], records["from"], records["to"] = 12, 1, 2
	props["can"] = map[string]any{"58": []any{"view", "update"}, "2": []any{"view"}}
	props["recordActions"] = map[string]any{
		"58": map[string]any{"publish": map[string]any{}, "preview": map[string]any{"url": "/admin/posts/58/preview"}},
		"2":  map[string]any{"publish": map[string]any{"disabled": true, "tooltip": "Only editors publish."}},
	}
	props["bulkActions"] = map[string]any{"58": []any{"delete"}, "2": []any{}}
	body, err := json.Marshal(page)
	if err != nil {
		t.Fatal(err)
	}
	response.Body = string(body)

	return response
}

func TestAListAndARelationManagersTableAnswerTheSameAssertions(t *testing.T) {
	list := ReadList(t, twoPosts(t))
	manager := &RelationManagerTable{}
	manager.self, manager.table = manager, &table{t: t, name: "the posts relation manager", props: list.table.props}

	list.AssertCanSeeTableRecords(58, "2").
		AssertCanNotSeeTableRecords(59, "post-58").
		AssertCountTableRecords(12).
		AssertRecordAllowed(schema.RecordAbilityUpdate, 58).
		AssertRecordForbidden(schema.RecordAbilityUpdate, "2").
		AssertRecordActionVisible(58, "publish").
		AssertRecordActionEnabled(58, "publish").
		AssertRecordActionDisabled(2, "publish", "Only editors publish.").
		AssertRecordActionHidden(2, "preview").
		AssertRecordActionHasURL(58, "preview", "/admin/posts/58/preview").
		AssertCellLabel(58, "category_id", "News").
		AssertCellEnabled(58, "featured").
		AssertCellDisabled("2", "featured").
		AssertBulkActionAllowed(58, "delete").
		AssertBulkActionNotAllowed(2, "delete")
	manager.AssertCanSeeTableRecords(58, "2").
		AssertCanNotSeeTableRecords(59).
		AssertCountTableRecords(12).
		AssertRecordAllowed(schema.RecordAbilityUpdate, "58").
		AssertRecordForbidden(schema.RecordAbilityUpdate, 2).
		AssertRecordActionDisabled("2", "publish", "").
		AssertCellDisabled(2, "featured").
		AssertBulkActionAllowed("58", "delete")
	if keys := list.Keys(); !slices.Equal(keys, []string{"58", "2"}) {
		t.Errorf("the list's keys are %v", keys)
	}
	if keys := manager.Keys(); !slices.Equal(keys, list.Keys()) {
		t.Errorf("the manager's keys are %v", keys)
	}
}

func TestAKeyReadsAsThePageWritesARouteKey(t *testing.T) {
	for key, want := range map[any]string{58: "58", int64(58): "58", "58": "58", "rust-in-production": "rust-in-production", 1.5: "1.5"} {
		if got := keyText(key); got != want {
			t.Errorf("the key %#v reads as %q, not %q", key, got, want)
		}
	}
}
