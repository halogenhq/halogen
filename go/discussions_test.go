package halogen

import (
	"reflect"
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/schema"

	"go.laravel.com/auth"
)

func TestTheEmailLeadsToThePageTheUserReachesTheDiscussionThrough(t *testing.T) {
	toast := NewNotification("Ann mentioned you").Actions(NewNotificationAction("Open").URL("/admin/posts/1/edit")).Toast(t.Context())
	email := discussionEmail("halogen-admin", toast)
	if email.Title != "Ann mentioned you" || email.Action != "Open" || email.URL != "/admin/posts/1/edit" {
		t.Errorf("the email reads %+v", email)
	}
	if message := email.Build(langtest.Words{}.In(t, "en")); message.Subject != "Ann mentioned you" || message.View != "halogen-admin::mail.discussion" {
		t.Errorf("the email builds %+v", message)
	}
}

func TestAMessageShowsItsBodyToWhoeverMayEditItAlone(t *testing.T) {
	p := NewPanel[discussant, func() auth.Ability[discussant]]("admin", nil)
	stored := storedMessage{id: "01J", author: &discussant{id: "1"}, body: "**Cut** it?"}
	moderated := &discussionContext{canModerate: true}

	own, err := p.engine.message(t.Context(), "1", &discussionContext{}, stored)
	if err != nil {
		t.Fatal(err)
	}
	if own.Body == nil || own.IsOwn == nil || own.CanEdit == nil || own.CanDelete == nil || !strings.Contains(own.BodyHTML, "<strong>Cut</strong>") {
		t.Errorf("the author reads %+v", own)
	}
	other, _ := p.engine.message(t.Context(), "2", &discussionContext{}, stored)
	if other.Body != nil || other.IsOwn != nil || other.CanEdit != nil {
		t.Errorf("another reader reads %+v", other)
	}
	if byModerator, _ := p.engine.message(t.Context(), "2", moderated, stored); byModerator.CanDelete == nil || byModerator.Body == nil {
		t.Errorf("a moderator reads %+v", byModerator)
	}
	stored.deletedAt = new(stored.createdAt)
	deleted, _ := p.engine.message(t.Context(), "1", moderated, stored)
	if deleted.BodyHTML != "" || deleted.Body != nil || deleted.CanEdit != nil || deleted.Deleted == nil {
		t.Errorf("a deleted message reads %+v", deleted)
	}
}

func TestADiscussionShowsAUserByTheirKeyNameAndAvatarAlone(t *testing.T) {
	p := NewPanel[discussant, func() auth.Ability[discussant]]("admin", nil)
	shown, err := p.engine.discussionUser(t.Context(), &discussant{id: "7", Name: "An Pham", Email: "an@example.com"})
	if err != nil {
		t.Fatal(err)
	}
	if want := (schema.DiscussionUser{ID: schema.IntKey(7), Name: "An Pham"}); !reflect.DeepEqual(shown, want) {
		t.Errorf("the discussion shows %+v", shown)
	}
}

type discussant struct {
	id    string
	Name  string `json:"name"`
	Email string `json:"email"`
}

func (u discussant) AuthIdentifier() string    { return u.id }
func (u discussant) AuthPassword() string      { return "" }
func (u discussant) AuthRememberToken() string { return "" }
