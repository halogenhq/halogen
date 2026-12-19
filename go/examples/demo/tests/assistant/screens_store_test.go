package assistant_test

import (
	"encoding/json/jsontext"
	"slices"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/db"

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

// A screen comes out of a conversation, whose rows are encrypted, and its words may name what the conversation read.
func TestASavedScreensTitleAndQueriesAreEncryptedAndListInTitleOrder(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := strconv.FormatInt(tests.Staff(t, ctx, models.RoleEditor).ID, 10)
	screen := jsontext.Value(`{"title":"Fees of Lan Pham","parts":[{"type":"table","resource":"posts","search":"Lan Pham"}]}`)
	for _, title := range []string{"Fees of Lan Pham", "Desk", "Archive"} {
		if _, err := admin.Screens.Save(ctx, editor, "/screens-store-test", title, screen); err != nil {
			t.Fatal(err)
		}
	}

	for _, column := range []string{"title", "screen"} {
		stored, err := db.Table("halogen_screens").WhereEq("panel", "/screens-store-test").Pluck[string](ctx, column)
		if err != nil || len(stored) != 3 {
			t.Fatalf("the table holds %d screens: %v", len(stored), err)
		}
		for _, text := range stored {
			if strings.Contains(text, "Lan Pham") || strings.Contains(text, "Desk") {
				t.Errorf("a screen's %s holds its words as they are: %s", column, text)
			}
		}
	}
	listed, err := admin.Screens.List(ctx, editor, "/screens-store-test")
	if err != nil {
		t.Fatal(err)
	}
	var titles []string
	for _, saved := range listed {
		titles = append(titles, saved.Title)
	}
	if want := []string{"Archive", "Desk", "Fees of Lan Pham"}; !slices.Equal(titles, want) {
		t.Errorf("the screens list as %v, not %v", titles, want)
	}
}
