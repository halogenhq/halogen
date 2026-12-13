package staff

import (
	"net/url"
	"reflect"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestAnEditorPagesBackThroughTheirReviews(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")
	reviews := func(cursor string) schema.CursorPaginator {
		path := "/admin/forge/staff/2/edit?relation=reviewed_posts&reviewed_posts[cursor]=" + url.QueryEscape(cursor)
		return editor.Get(path).AssertOK().Prop[schema.CursorPaginator]("relationManager:reviewed_posts.records")
	}
	first := reviews("")
	if first.NextCursor == nil || first.PrevCursor != nil {
		t.Fatal("expected the first ten reviews")
	}
	next := reviews(*first.NextCursor)
	if next.PrevCursor == nil || len(next.Data) == 0 || string(next.Data[0]["id"]) == string(first.Data[0]["id"]) {
		t.Fatal("the next cursor didn't advance the manager")
	}
	previous := reviews(*next.PrevCursor)
	if previous.PrevCursor != nil || !reflect.DeepEqual(previous.Data, first.Data) {
		t.Error("the previous cursor didn't recover the first ten reviews")
	}
}
