package halogen_test

import (
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/collaboration"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/discussions"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

// discussed is a resource whose records have discussions, and whose title
// is a collaborative editor, a fixture of a panel that keeps neither.
func discussed() *halogen.Resource[post, user] {
	return halogen.NewResource[post, user]().
		Policy(open[post]()).
		Discussions().
		Form(func(p *post) *form.Form {
			return form.New(form.NewRichEditor(&p.Title).Collaborative())
		}).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
}

func TestDiscussionsNotifyThroughThePanelsDatabaseNotifications(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone()).
		Renderer(halogentest.NewFixtureRenderer()).
		Discussions(discussions.New[user]("halogen_discussion_messages")))
	if !strings.Contains(message, "the admin panel's discussions notify through its database notifications: add DatabaseNotifications to the panel") {
		t.Fatalf("the boot fails with %s", message)
	}
}

func TestDiscussionMailNeedsDiscussionsAndAUserWhoReceivesMail(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone()).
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

func TestAResourceWithDiscussionsAndACollaborativeFieldNeedsThePanelsStores(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone()).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(discussed()))
	for _, want := range []string{
		"the admin panel's posts resource has discussions, which the panel keeps nowhere: add Discussions to the panel",
		"the admin panel's posts resource's title editor is collaborative, and the panel keeps no drafts: add CollaborationDrafts to the panel",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot fails with %s, without %q", message, want)
		}
	}
}

func TestADraftsRetentionIsAPositiveDurationOfAPanelThatKeepsDrafts(t *testing.T) {
	for _, panel := range []*halogen.Panel[user]{
		halogen.NewPanel("admin", everyone()).CollaborationDraftRetention(24 * time.Hour),
		halogen.NewPanel("admin", everyone()).CollaborationDrafts(collaboration.New("halogen_collaboration_drafts")).CollaborationDraftRetention(0),
	} {
		if message := boot(t, panel.Renderer(halogentest.NewFixtureRenderer())); !strings.Contains(message, "CollaborationDraftRetention needs CollaborationDrafts and a positive duration") {
			t.Errorf("the boot fails with %s", message)
		}
	}
}

func TestAPanelsDiscussionsAreAPackageOfTheApplication(t *testing.T) {
	notifications := databasenotifications.New("notifications")
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{notifications, halogen.NewPanel("admin", everyone()).
		Renderer(halogentest.NewFixtureRenderer()).
		DatabaseNotifications(notifications).
		Discussions(discussions.New[user]("halogen_discussion_messages"))}})
	if err == nil || !strings.Contains(err.Error(), "halogen: the admin panel keeps discussions that the application doesn't register: list their discussions value among its packages before the panel") {
		t.Fatalf("the application starts with %v", err)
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
		if store.IsRegistered() {
			t.Error("discussions that failed to register count as registered")
		}
	}
}
