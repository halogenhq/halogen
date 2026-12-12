package media

import (
	"fmt"
	"testing"

	"go.laravel.com/storage"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/stores"
	"demo/tests"
)

func TestThePhotoDeskUsesTheFileNameToBreakTiesAcrossPages(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	for i := range 27 {
		if err := storage.Use("local").Put(ctx, fmt.Sprintf("posts/slide-%02d.PNG", i), []byte("slide")); err != nil {
			t.Fatal(err)
		}
	}
	for _, name := range []string{".slide.jpg", "slide.txt", "drafts/slide.jpg"} {
		if err := storage.Use("local").Put(ctx, "posts/"+name, []byte("slide")); err != nil {
			t.Fatal(err)
		}
	}
	for i, title := range []string{"forge", "anvil"} {
		page := editor.Get(fmt.Sprintf("/admin/%s/media?sort=-size&search=%%20SLIDE%%20&per_page=3&page=%d", title, i+1)).AssertOK()
		rows := page.Prop[[]stores.MediaFile]("records.data")
		if page.Prop[int]("records.total") != 27 || len(rows) != min(25, 27-25*i) {
			t.Fatalf("page %d: %v", i+1, rows)
		}
		for j, row := range rows {
			if row.Name != fmt.Sprintf("slide-%02d.PNG", i*25+j) || row.Size != 5 {
				t.Errorf("row %d: %+v", j, row)
			}
		}
	}
}
