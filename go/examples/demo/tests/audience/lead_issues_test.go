package audience

import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// A post's and a meetup's "Issues that led with it" tab lists the issues
// whose lead points at the record by its type and its key, and writes both
// when it creates, associates or dissociates one.

func TestAnIssueCreatedOnAPostsTabLeadsWithThePost(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	issues := halogentest.NewRelationManager("/admin/forge/posts/1", "issues")

	halogentest.ReadRelationManager(t, issues.Reload(editor), "issues").
		AssertHeaderActionVisible("create").
		AssertHeaderActionVisible("associate")
	issues.Store(editor.WithoutRedirects(), map[string]any{"number": 7, "subject": "Rust 1.92, a month on"}).AssertFound()

	created, err := model.Query[models.Issue]().WhereEq("subject", "Rust 1.92, a month on").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if created.LeadType == nil || *created.LeadType != "post" || created.LeadID == nil || *created.LeadID != 1 {
		t.Fatalf("the tab created an issue that leads with %v %v", created.LeadType, created.LeadID)
	}
	if created.PublicationID != tests.Forge(t, ctx).ID || created.Status != models.IssueStatusDraft {
		t.Fatalf("the tab created %+v", created)
	}
	halogentest.ReadRelationManager(t, issues.Reload(editor), "issues").AssertCanSeeTableRecords(created.ID)
}

func TestAMeetupsTabAssociatesAnUnsentIssueAndDissociatesIt(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor)
	issues := halogentest.NewRelationManager("/admin/forge/meetups/6", "issues")

	// Associate offers the draft alone: the sent issues keep their leads,
	// the scheduled one leads with the meetup already, and The Anvil's draft
	// is another title's.
	options := issues.Linkable(editor, "associate", "").AssertOK().JSON[[]schema.SelectOption]()
	if len(options) != 1 || options[0].Value != "6" {
		t.Fatalf("Associate offers %+v", options)
	}
	issues.Link(editor, "associate", 1).AssertUnprocessable()

	issues.Link(editor.WithoutRedirects(), "associate", 6).AssertFound()
	linked := client.Find[models.Issue](6)
	if linked.LeadType == nil || *linked.LeadType != "meetup" || linked.LeadID == nil || *linked.LeadID != 6 {
		t.Fatalf("the associate left the lead %v %v", linked.LeadType, linked.LeadID)
	}
	halogentest.ReadRelationManager(t, issues.Reload(editor), "issues").
		AssertCanSeeTableRecords(5, 6).
		AssertRecordActionVisible(6, "dissociate")

	issues.CallAction(editor.WithoutRedirects(), 6, "dissociate", nil).AssertFound()
	if unlinked := client.Find[models.Issue](6); unlinked.LeadType != nil || unlinked.LeadID != nil {
		t.Fatalf("the dissociate left the lead %v %v", unlinked.LeadType, unlinked.LeadID)
	}

	// The post whose key is the meetup's lists none of the meetup's issues.
	halogentest.ReadRelationManager(t, halogentest.NewRelationManager("/admin/forge/posts/6", "issues").Reload(editor), "issues").
		AssertCanNotSeeTableRecords(5)
}

func TestASentIssueKeepsTheMeetupItLedWith(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor)
	issues := halogentest.NewRelationManager("/admin/forge/meetups/2", "issues")

	halogentest.ReadRelationManager(t, issues.Reload(editor), "issues").
		AssertRecordActionVisible(2, "edit").
		AssertRecordActionHidden(2, "dissociate")
	issues.CallAction(editor.WithoutRedirects(), 2, "dissociate", nil).AssertFound()
	halogentest.AssertActionHalted(t, issues.Page(editor))
	if lead := client.Find[models.Issue](2).LeadID; lead == nil || *lead != 2 {
		t.Fatalf("the sent issue leads with %v", lead)
	}
}

func TestOnlyAnEditorLinksAnIssueToAMeetup(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator)
	issues := halogentest.NewRelationManager("/admin/forge/meetups/6", "issues")

	// A moderator organises the meetup, so its tab shows, but the editors
	// compose the newsletter.
	halogentest.ReadRelationManager(t, issues.Reload(moderator), "issues").
		AssertCanSeeTableRecords(5).
		AssertHeaderActionHidden("create").
		AssertRecordActionHidden(5, "dissociate")
	issues.Link(moderator.WithoutRedirects(), "associate", 6).AssertFound()
	halogentest.AssertActionHalted(t, issues.Page(moderator))
	if lead := client.Find[models.Issue](6).LeadType; lead != nil {
		t.Fatalf("a moderator linked the draft to a %s", *lead)
	}
}
