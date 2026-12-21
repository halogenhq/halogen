package halogen

import (
	"context"
	"testing"
)

func TestAnEntryKeepsEarlierValuesWhenItChangedARecordThatStays(t *testing.T) {
	for event, keeps := range map[string]bool{
		"updated":           true,
		"values_restored":   true,
		"publish":           true,
		"created":           false,
		"deleted":           false,
		"files_not_deleted": false,
		"page_saved":        false,
		"export_downloaded": false,
	} {
		entry := storedActivity{Activity: Activity{Event: event, RecordKey: "7"}}
		if got := keepsEarlierValues(entry); got != keeps {
			t.Errorf("an entry of %s keeps earlier values: %v", event, got)
		}
	}
	if keepsEarlierValues(storedActivity{Activity: Activity{Event: "publish"}}) {
		t.Error("a run on no record keeps earlier values")
	}
}

func TestOnlyTheRestoredRecordsUpdateNamesTheEntryItRestores(t *testing.T) {
	ctx := context.WithValue(t.Context(), restoreKey{}, restoreMark{"/admin", "posts", "7", "01JRESTOREDFROM0000000000"})
	update := Activity{Panel: "/admin", Resource: "posts", RecordKey: "7", Event: "updated"}
	if from, ok := restoredFrom(ctx, update); !ok || from != "01JRESTOREDFROM0000000000" {
		t.Errorf("the restore's update names %q, %v", from, ok)
	}
	for _, other := range []Activity{
		{Panel: "/admin", Resource: "posts", RecordKey: "8", Event: "updated"},
		{Panel: "/admin", Resource: "categories", RecordKey: "7", Event: "updated"},
		{Panel: "/desk", Resource: "posts", RecordKey: "7", Event: "updated"},
		{Panel: "/admin", Resource: "posts", RecordKey: "7", Event: "files_not_deleted"},
	} {
		if _, ok := restoredFrom(ctx, other); ok {
			t.Errorf("%+v names the restored entry", other)
		}
	}
	if _, ok := restoredFrom(t.Context(), update); ok {
		t.Error("an update that restores nothing names an entry")
	}
}
