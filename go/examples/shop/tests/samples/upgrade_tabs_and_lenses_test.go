package samples

import (
	"encoding/json/jsontext"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/crypt"
	"go.laravel.com/db"

	"shop/admin"
	"shop/database/factories"
	"shop/docs/upgrade/0-8/migrations"
	"shop/tests"
)

func TestAScreenSavedIn07OpensWithItsTab(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	owner := client.Create(factories.User.State(factories.Staff))
	key := strconv.FormatInt(owner.ID, 10)
	parts := `[{"type":"table","resource":"orders","read":"pending"},` +
		`{"type":"stats","stats":[{"label":"To restock","resource":"products","read":"low-stock","aggregate":"count"}]}]`
	saved, err := admin.Screens.Save(ctx, key, "/admin", "Today", jsontext.Value(`{"title":"Today","parts":`+parts+`}`))
	if err != nil {
		t.Fatal(err)
	}
	if err := db.Table("halogen_conversations").Insert(ctx, db.Values{
		"id": "01jf8z7w2m3k4q5r6s7t8v9w0x", "panel": "/admin", "user_id": owner.ID, "title": crypt.NewEncrypted("Today"),
		"last_message_at": saved.UpdatedAt, "created_at": saved.UpdatedAt, "updated_at": saved.UpdatedAt,
	}); err != nil {
		t.Fatal(err)
	}
	steps := `{"messages":[{"content":[{"arguments":{"parts":` + parts + `},"id":9007199254740993}]}]}`
	if err := db.Table("halogen_conversation_messages").Insert(ctx, db.Values{
		"id": "01jf8z7w2m3k4q5r6s7t8v9w0y", "conversation_id": "01jf8z7w2m3k4q5r6s7t8v9w0x", "position": 1,
		"role": "assistant", "status": "completed", "parts": crypt.NewEncrypted(jsontext.Value(`[]`)),
		"steps": crypt.NewEncrypted(jsontext.Value(steps)), "created_at": saved.UpdatedAt, "updated_at": saved.UpdatedAt,
	}); err != nil {
		t.Fatal(err)
	}

	if err := migrations.NameTabsAndLensesApart.Run(ctx); err != nil {
		t.Fatal(err)
	}

	page := client.ActingAs(&owner).Client.Get("/admin/screens/" + saved.ID).AssertOK()
	if list := page.Prop[string]("view.parts.0.listUrl"); !strings.HasSuffix(list, "/admin/orders?tab=pending") {
		t.Errorf("the table leads to %s", list)
	}
	found, _, err := admin.Screens.Find(ctx, key, "/admin", saved.ID)
	if err != nil {
		t.Fatal(err)
	}
	kept, err := db.Table("halogen_conversation_messages").Value[crypt.Encrypted[jsontext.Value]](ctx, "steps")
	if err != nil {
		t.Fatal(err)
	}
	for _, value := range []string{string(found.Screen), string(kept.Value)} {
		if !strings.Contains(value, `"tab":"pending"`) || !strings.Contains(value, `"lens":"low-stock"`) || strings.Contains(value, `"read"`) {
			t.Errorf("a query has another name: %s", value)
		}
	}
	if !strings.Contains(string(kept.Value), "9007199254740993") {
		t.Errorf("a number lost its digits: %s", kept.Value)
	}

	if err := migrations.NameTabsAndLensesTogether.Run(ctx); err != nil {
		t.Fatal(err)
	}
	undone, err := db.Table("halogen_conversation_messages").Value[crypt.Encrypted[jsontext.Value]](ctx, "steps")
	if err != nil {
		t.Fatal(err)
	}
	for _, name := range []string{`"read":"pending"`, `"read":"low-stock"`} {
		if !strings.Contains(string(undone.Value), name) {
			t.Errorf("the steps have no %s again: %s", name, undone.Value)
		}
	}
	if value := string(undone.Value); strings.Contains(value, `"tab"`) || strings.Contains(value, `"lens"`) {
		t.Errorf("a query keeps the name of 0.8: %s", value)
	}
}
