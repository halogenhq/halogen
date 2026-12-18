package comments

import (
	"fmt"
	"strings"
	"testing"

	"demo/models"
	"demo/tests"
)

func TestACommentIsTitledByItsReaderAndItsPost(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator)
	comment := client.Find[models.Comment](1)
	// The seeded moderator reads the newsroom's catalog in Vietnamese.
	title := "Bình luận của " + comment.AuthorName + " về " + client.Find[models.Post](comment.PostID).Title

	moderator.Get(fmt.Sprintf("%s/%d/edit", queue, comment.ID)).AssertOK().AssertProp("record.$title", title)
	pending := moderator.Get(queue + "?tab=pending").AssertOK()
	named := "Bình luận của " + pending.Prop[string]("records.data.0.author_name") + " về "
	if title := pending.Prop[string]("records.data.0.$title"); !strings.HasPrefix(title, named) {
		t.Errorf("the queue's first comment is titled %q, not %q", title, named)
	}
}
