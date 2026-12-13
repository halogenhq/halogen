package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"strings"
	"testing"
	"unicode/utf8"

	"halogenhq.dev/halogen/schema"
)

func keys(texts ...string) []jsontext.Value {
	values := make([]jsontext.Value, len(texts))
	for i, text := range texts {
		values[i] = jsontext.Value(text)
	}

	return values
}

func TestAnExcerptIsOneLineCutAtItsLength(t *testing.T) {
	if got := discussionExcerptOf("Cut the\n\nintro?"); got != "Cut the intro?" {
		t.Errorf("the excerpt is %q", got)
	}
	cut := discussionExcerptOf(strings.Repeat("word ", 60))
	if !strings.HasSuffix(cut, "…") || utf8.RuneCountInString(cut) > discussionExcerpt+1 {
		t.Errorf("the long excerpt is %q", cut)
	}
}

func TestMentionsLeaveOutTheAuthorAndRepeats(t *testing.T) {
	got := distinctMentions(keys(`2`, `"2"`, `1`, `3`), "1")
	if want := keys(`2`, `3`); !reflect.DeepEqual(got, want) {
		t.Errorf("the mentions are %s, not %s", got, want)
	}
}

func TestMentionsStopAtTheLimit(t *testing.T) {
	var many []jsontext.Value
	for key := range 30 {
		encoded, _ := json.Marshal(key + 10)
		many = append(many, encoded)
	}
	if got := len(distinctMentions(many, "1")); got != maxMentions {
		t.Errorf("a message keeps %d mentions", got)
	}
}

func TestAMentionOfANonReaderIsUnnotified(t *testing.T) {
	got := unnotifiedMentions(keys(`2`, `3`, `99`, `1`), keys(`2`), "1")
	if want := keys(`3`, `99`); !reflect.DeepEqual(got, want) {
		t.Errorf("the unnotified mentions are %s, not %s", got, want)
	}
}

func TestAForgedKeyOfAnotherTypeIsUnnotified(t *testing.T) {
	got := unnotifiedMentions(keys(`{"id": 2}`), keys(`2`), "1")
	if want := keys(`{"id": 2}`); !reflect.DeepEqual(got, want) {
		t.Errorf("the unnotified mentions are %s, not %s", got, want)
	}
	// The contract writes a key as an integer or a string, so a forged
	// object's key reads as its JSON text.
	if key := mentionKey(got[0]); key.String() != `{"id":2}` || !key.IsString() {
		t.Errorf("the forged key reads %v", key)
	}
	if key := mentionKey(jsontext.Value(`999`)); key.IsString() || key.String() != "999" {
		t.Errorf("a number's key reads %v", key)
	}
}

func delivery(url string) DiscussionDelivery {
	return DiscussionDelivery{
		Panel:        "admin",
		ContextType:  "posts",
		ContextKey:   "1",
		Reason:       DiscussionReasonMention,
		Notification: NewNotification("Ann mentioned you").Actions(NewNotificationAction("Open").URL(url)).Toast(),
	}
}

func TestADeliveryRoundTripsThroughTheQueue(t *testing.T) {
	sent := delivery("/admin/posts/1")
	encoded, err := json.Marshal(sent)
	if err != nil {
		t.Fatal(err)
	}
	var fields map[string]any
	if err := json.Unmarshal(encoded, &fields); err != nil {
		t.Fatal(err)
	}
	if fields["context_type"] != "posts" || fields["contextType"] != nil || fields["reason"] != "mention" {
		t.Errorf("the delivery encodes as %s", encoded)
	}
	var read DiscussionDelivery
	if err := json.Unmarshal(encoded, &read); err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(read, sent) {
		t.Errorf("the delivery reads back as %+v", read)
	}
}

func TestTheChannelChecksTheActionURLs(t *testing.T) {
	if err := delivery("/admin/posts/1").Validate(); err != nil {
		t.Errorf("a relative URL fails with %v", err)
	}
	if err := delivery("javascript:x").Validate(); err == nil {
		t.Error("the channel delivers a script's URL")
	}
}

func TestTheEmailLeadsToThePageTheUserReachesTheDiscussionThrough(t *testing.T) {
	toast := delivery("/admin/posts/1").Notification
	toast.Actions[0].URL = new("/admin/posts/1/edit")
	email := discussionEmail("halogen-admin", toast)
	if email.Title != "Ann mentioned you" || email.Action != "Open" || email.URL != "/admin/posts/1/edit" {
		t.Errorf("the email reads %+v", email)
	}
	if message := email.Build(); message.Subject != "Ann mentioned you" || message.View != "halogen-admin::mail.discussion" {
		t.Errorf("the email builds %+v", message)
	}
}

func TestAMessageShowsItsBodyToWhoeverMayEditItAlone(t *testing.T) {
	p := NewPanel[discussant]("admin", nil)
	author := discussant{id: "1"}
	stored := StoredMessage[discussant]{ID: "01J", Author: &author, Body: "**Cut** it?"}
	moderated := &discussionContext{canModerate: true}

	own, err := p.message("1", &discussionContext{}, stored)
	if err != nil {
		t.Fatal(err)
	}
	if own.Body == nil || own.IsOwn == nil || own.CanEdit == nil || own.CanDelete == nil || !strings.Contains(own.BodyHTML, "<strong>Cut</strong>") {
		t.Errorf("the author reads %+v", own)
	}
	other, _ := p.message("2", &discussionContext{}, stored)
	if other.Body != nil || other.IsOwn != nil || other.CanEdit != nil {
		t.Errorf("another reader reads %+v", other)
	}
	if byModerator, _ := p.message("2", moderated, stored); byModerator.CanDelete == nil || byModerator.Body == nil {
		t.Errorf("a moderator reads %+v", byModerator)
	}
	stored.DeletedAt = new(stored.CreatedAt)
	deleted, _ := p.message("1", moderated, stored)
	if deleted.BodyHTML != "" || deleted.Body != nil || deleted.CanEdit != nil || deleted.Deleted == nil {
		t.Errorf("a deleted message reads %+v", deleted)
	}
}

func TestADiscussionShowsAUserByTheirKeyNameAndAvatarAlone(t *testing.T) {
	p := NewPanel[discussant]("admin", nil)
	shown, err := p.discussionUser(&discussant{id: "7", Name: "An Pham", Email: "an@example.com"})
	if err != nil {
		t.Fatal(err)
	}
	if want := (schema.DiscussionUser{ID: schema.IntKey(7), Name: "An Pham"}); !reflect.DeepEqual(shown, want) {
		t.Errorf("the discussion shows %+v", shown)
	}
}

// discussant is a panel's user in these tests.
type discussant struct {
	id    string
	Name  string `json:"name"`
	Email string `json:"email"`
}

func (u discussant) AuthIdentifier() string    { return u.id }
func (u discussant) AuthPassword() string      { return "" }
func (u discussant) AuthRememberToken() string { return "" }
