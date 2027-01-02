package halogen_test

import (
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/collaboration"
	"halogenhq.dev/halogen/discussions"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

// Its records have discussions, and its title is a collaborative editor, in a panel that keeps neither.
func discussed() *halogen.Resource[post, user] {
	return panels.NewResource[post]().
		Policy(open[post]()).
		Discussions().
		Form(func(p *post) *form.Form {
			return form.New(form.NewRichEditor(&p.Title).Collaborative())
		}).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
}

func TestDiscussionsNotifyThroughThePanelsDatabaseNotifications(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		Discussions(discussions.New[user]("halogen_discussion_messages")))
	if !strings.Contains(message, "the admin panel's discussions notify through its database notifications: add DatabaseNotifications to the panel") {
		t.Fatalf("the boot fails with %s", message)
	}
}

func TestDiscussionMailNeedsDiscussionsAndAUserWhoReceivesMail(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		DiscussionMail(halogen.DiscussionReasonMention))
	for _, want := range []string{
		"the admin panel's DiscussionMail mails the discussions' notifications: add Discussions to the panel",
		"isn't a mail.Recipient: give it a MailAddress method",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot fails with %s, without %q", message, want)
		}
	}
}

func TestDiscussionMutesNeedDiscussions(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		DiscussionMutes(discussions.NewMutes("halogen_discussion_mutes")))
	if want := "the admin panel's DiscussionMutes keeps what users mute in its discussions: add Discussions to the panel"; !strings.Contains(message, want) {
		t.Fatalf("the boot fails with %s, without %q", message, want)
	}
}

func TestAResourceWithDiscussionsAndACollaborativeFieldNeedsThePanelsStores(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(discussed()))
	for _, want := range []string{
		"the admin panel's posts resource has discussions, which the panel keeps nowhere: add Discussions to the panel",
		"the admin panel's posts resource's title editor is collaborative, and the panel keeps no drafts: add CollaborationDrafts to the panel",
		"the admin panel's posts resource's title editor is collaborative, which its editors share over a broadcast: add Broadcasting to the panel",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot fails with %s, without %q", message, want)
		}
	}
}

func TestADraftsRetentionIsAPositiveDurationOfAPanelThatKeepsDrafts(t *testing.T) {
	drafts := collaboration.New("halogen_collaboration_drafts")
	for want, panel := range map[string]*halogen.Panel[user]{
		"CollaborationDraftRetention prunes drafts that the panel doesn't keep: add CollaborationDrafts": halogen.NewPanel("admin", everyone).CollaborationDraftRetention(24 * time.Hour),
		"CollaborationDraftRetention takes a duration above zero, such as 7*24*time.Hour":                halogen.NewPanel("admin", everyone).CollaborationDrafts(drafts).CollaborationDraftRetention(0),
	} {
		if message := boot(t, panel.Renderer(halogentest.NewFixtureRenderer())); !strings.Contains(message, want) {
			t.Errorf("the boot fails with %s, without %q", message, want)
		}
	}
	first := halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).CollaborationDraftRetention(24 * time.Hour).CollaborationDrafts(drafts)
	if err := first.Check(); err != nil {
		t.Errorf("a retention before its drafts fails the boot: %v", err)
	}
}

func TestTheDiscussionsNameTheirTableAndASearchedColumn(t *testing.T) {
	for _, store := range []*discussions.Discussions[user]{
		discussions.New[user](""),
		discussions.New[user]("halogen_discussion_messages").Search(),
	} {
		if _, err := laravel.New(laravel.Options{Packages: []laravel.Package{store}}); err == nil {
			t.Error("the application starts with discussions that name no table or no searched column")
		}
	}
}
