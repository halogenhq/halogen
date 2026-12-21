package comments

import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// A section's Comments page lists the comments on the section's posts,
// through the posts, where its editor moderates the whole section at once.

const opinion = "/admin/forge/categories/opinion"

func TestASectionsEditorApprovesTheCommentsOnItsPosts(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	comments := halogentest.NewRelationManager(opinion, "comments")
	// Post 22 is in Opinion, and post 1 in News.
	pending := models.Comment{PostID: 22, AuthorName: "Quill Reader", AuthorEmail: "quill.reader@readers.test", Body: "Fair, but what about 1.85?", Status: models.CommentStatusPending}
	if err := model.Create(ctx, &pending); err != nil {
		t.Fatal(err)
	}

	page := editor.Get(opinion + "/comments").AssertOK().AssertInertia("Halogen/Resources/Related")
	halogentest.ReadRelationManager(t, page, "comments").
		AssertCanSeeTableRecords(pending.ID).
		AssertCanNotSeeTableRecords(1).
		AssertHeaderActionHidden("create").
		AssertRecordActionVisible(pending.ID, "approve")

	comments.CallAction(editor.WithoutRedirects(), pending.ID, "approve", nil).AssertFound()
	if status := client.Find[models.Comment](pending.ID).Status; status != models.CommentStatusApproved {
		t.Fatalf("the approval left the comment %s", status)
	}

	// The page reaches no comment of another section.
	comments.CallAction(editor, 1, "approve", nil).AssertNotFound()
	if status := client.Find[models.Comment](1).Status; status != models.CommentStatusPending {
		t.Fatalf("the page approved News's comment: %s", status)
	}
}

func TestASectionsCommentsPageFilesNoComment(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	before, err := model.Query[models.Comment]().Count(ctx)
	if err != nil {
		t.Fatal(err)
	}

	halogentest.NewRelationManager(opinion, "comments").
		Store(editor, map[string]any{"author_name": "Reader", "body": "A fair take."}).
		AssertForbidden()
	if after, err := model.Query[models.Comment]().Count(ctx); err != nil || after != before {
		t.Fatalf("the page filed a comment: %d comments, then %d, %v", before, after, err)
	}
}

func TestAContributorReadsNoSectionsComments(t *testing.T) {
	client := tests.New(t)
	tests.As(t, client, models.RoleContributor).Get(opinion + "/comments").AssertForbidden()
}
