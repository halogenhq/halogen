package assistant_test

import (
	"encoding/json/jsontext"
	"strconv"
	"testing"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

func TestTheScreensStoreReadsBackTheScreenThatItSaved(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := strconv.FormatInt(tests.Staff(t, ctx, models.RoleEditor).ID, 10)
	screen := jsontext.Value(`{"title":"Review desk","parts":[{"type":"table","resource":"posts","per_page":10}]}`)

	saved, err := admin.Screens.Save(ctx, editor, "/screens-store-test", "Review desk", screen)
	if err != nil {
		t.Fatal(err)
	}
	found, ok, err := admin.Screens.Find(ctx, editor, "/screens-store-test", saved.ID)
	if err != nil || !ok {
		t.Fatalf("the store doesn't find the screen that it saved: %v, %v", ok, err)
	}
	listed, err := admin.Screens.List(ctx, editor, "/screens-store-test")
	if err != nil || len(listed) != 1 {
		t.Fatalf("the store lists %d screens: %v", len(listed), err)
	}
	for _, read := range []jsontext.Value{found.Screen, listed[0].Screen} {
		compact := read.Clone()
		if err := compact.Compact(); err != nil || string(compact) != string(screen) {
			t.Errorf("the store reads the screen back as %s, not %s: %v", read, screen, err)
		}
	}
}
