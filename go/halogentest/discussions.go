package halogentest

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"net/url"
	"slices"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/broadcast"
	"go.laravel.com/broadcasttest"
	"go.laravel.com/mail"
	"go.laravel.com/mailtest"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queuetest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/discussion"
	"halogenhq.dev/halogen/schema"
)

// MessageInput is a message that PostMessage posts, as a discussion's
// composer sends it:
//
//	halogentest.NewMessageInput("Can we cut the intro?").Mention(reviewer)
type MessageInput struct {
	body     string
	parentID *string
	mentions []any
	asks     bool
}

// NewMessageInput returns a message whose body is the Markdown body.
func NewMessageInput(body string) *MessageInput {
	return &MessageInput{body: body, mentions: []any{}}
}

// ReplyTo replies to the message whose ID is id.
func (m *MessageInput) ReplyTo(id string) *MessageInput {
	m.parentID = &id

	return m
}

// Mention mentions user, as the picker does, by their key.
func (m *MessageInput) Mention(user auth.Authenticatable) *MessageInput {
	identifier := user.AuthIdentifier()
	if n, err := strconv.ParseInt(identifier, 10, 64); err == nil {
		m.mentions = append(m.mentions, n)
	} else {
		m.mentions = append(m.mentions, identifier)
	}

	return m
}

// MentionKey mentions the user whose key is key, as a forged request might,
// whether or not they exist.
func (m *MessageInput) MentionKey(key any) *MessageInput {
	m.mentions = append(m.mentions, key)

	return m
}

// AsksAssistant has the assistant answer the message, as the picker's
// Assistant does. AssertAssistantAsked checks the job that answers it, and
// AssistantFake.On has a browser's panel answer with a fake provider.
func (m *MessageInput) AsksAssistant() *MessageInput {
	m.asks = true

	return m
}

func (m *MessageInput) json() map[string]any {
	message := map[string]any{"body": m.body, "parentId": m.parentID, "mentions": m.mentions}
	if m.asks {
		message["asksAssistant"] = true
	}

	return message
}

// Discussion reads the newest page of the discussion of the record whose
// page is at record, such as /admin/forge/posts/5, as its sheet does, which
// answers a DiscussionThread.
func Discussion(browser *webtest.Client, record string) *webtest.Response {
	return browser.GetJSON(record + "/discussion")
}

// PostMessage posts message in the discussion of the record whose page is
// at record, which answers a DiscussionPosted, with the mentions that
// notified nobody in its unnotified.
func PostMessage(browser *webtest.Client, record string, message *MessageInput) *webtest.Response {
	return browser.PostJSON(record+"/discussion", message.json())
}

// AskAgain has the assistant try again in the discussion of the record
// whose page is at record, where its answer whose ID is answer failed, which
// answers a DiscussionPosted.
func AskAgain(browser *webtest.Client, record, answer string) *webtest.Response {
	return browser.PostJSON(record+"/discussion/"+answer+"/answer", nil)
}

// AssertAssistantAsked fails t unless user asked the assistant in the
// discussion of the record of the resource slug whose primary key is key,
// through Laravel's queue fake:
//
//	queue := queuetest.New(client)
//	question := halogentest.NewMessageInput("@Assistant what is still open?").AsksAssistant()
//	halogentest.PostMessage(editor, "/admin/forge/posts/5", question).AssertCreated()
//	halogentest.AssertAssistantAsked(t, queue, "posts", 5, user)
func AssertAssistantAsked[U auth.Authenticatable](t testing.TB, fake *queuetest.Fake, slug string, key any, user *U) {
	t.Helper()
	var asked []string
	for _, pushed := range fake.Pushed[halogen.AnswerDiscussion[U]]() {
		resource, record := pushed.Job.Record()
		if resource == slug && record == keyString(key) && pushed.Job.User == (*user).AuthIdentifier() {
			return
		}
		asked = append(asked, "user "+pushed.Job.User+" on the "+resource+" record "+record)
	}
	t.Errorf("user %s didn't ask the assistant in the discussion of the %s record %v; those who asked: %s", (*user).AuthIdentifier(), slug, key, notificationsListed(asked))
}

// AssertAssistantNotAsked fails t when a user of the type U asked the
// assistant in a discussion.
func AssertAssistantNotAsked[U auth.Authenticatable](t testing.TB, fake *queuetest.Fake) {
	t.Helper()
	fake.AssertNotPushed[halogen.AnswerDiscussion[U]]()
}

// PageDiscussion reads the newest page of the discussion of the page at
// page, such as /admin/forge/settings, which answers a DiscussionThread.
func PageDiscussion(browser *webtest.Client, page string) *webtest.Response {
	return browser.GetJSON(page + "/discussion")
}

// PostPageMessage posts message in the discussion of the page at page,
// which answers a DiscussionPosted.
func PostPageMessage(browser *webtest.Client, page string, message *MessageInput) *webtest.Response {
	return browser.PostJSON(page+"/discussion", message.json())
}

// MentionCandidates asks the mention picker of the discussion of the record
// whose page is at record for the users whose searched columns contain
// search, which answers the DiscussionUsers who may read the record.
func MentionCandidates(browser *webtest.Client, record, search string) *webtest.Response {
	return browser.GetJSON(record + "/discussion/mentions?" + url.Values{"search": {search}}.Encode())
}

// ReadDiscussionThread returns the DiscussionThread that response answers,
// checked against the contract.
func ReadDiscussionThread(t testing.TB, response *webtest.Response) schema.DiscussionThread {
	t.Helper()
	var thread schema.DiscussionThread
	readDefinition(t, response, "pages.schema.json#/$defs/DiscussionThread", &thread)

	return thread
}

// ReadDiscussionPosted returns the DiscussionPosted that response answers,
// checked against the contract.
func ReadDiscussionPosted(t testing.TB, response *webtest.Response) schema.DiscussionPosted {
	t.Helper()
	var posted schema.DiscussionPosted
	readDefinition(t, response, "broadcast.schema.json#/$defs/DiscussionPosted", &posted)

	return posted
}

// ReadMentionCandidates returns the DiscussionUsers that the mention
// picker's response answers, each checked against the contract.
func ReadMentionCandidates(t testing.TB, response *webtest.Response) []schema.DiscussionUser {
	t.Helper()
	var raw []jsontext.Value
	if err := json.Unmarshal([]byte(response.Body), &raw); err != nil {
		t.Fatalf("the mention picker answers %s: %v", []byte(response.Body), err)
	}
	users := make([]schema.DiscussionUser, len(raw))
	for i, user := range raw {
		if err := Validate("pages.schema.json#/$defs/DiscussionUser", user); err != nil {
			t.Fatal(err)
		}
		if err := json.Unmarshal(user, &users[i]); err != nil {
			t.Fatal(err)
		}
	}

	return users
}

func readDefinition(t testing.TB, response *webtest.Response, definition string, into any) {
	t.Helper()
	if err := Validate(definition, []byte(response.Body)); err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal([]byte(response.Body), into); err != nil {
		t.Fatalf("the response %s doesn't read as %s: %v", []byte(response.Body), definition, err)
	}
}

// AssertDiscussionNotified fails t unless a message of a discussion
// notified user, through Laravel's notification fake:
//
//	notifications := notificationtest.New(client)
//	halogentest.PostMessage(writer, "/admin/forge/posts/5", halogentest.NewMessageInput("Can we cut the intro?").Mention(reviewer)).AssertCreated()
//	halogentest.AssertDiscussionNotified(t, notifications, reviewer)
func AssertDiscussionNotified(t testing.TB, fake *notificationtest.Fake, user auth.Authenticatable) {
	t.Helper()
	AssertDiscussionNotifiedWhere(t, fake, user, func(schema.Notification) bool { return true })
}

// AssertDiscussionNotifiedWhere fails t unless a message of a discussion
// notified user with a notification that match accepts, as their
// notifications would store it.
func AssertDiscussionNotifiedWhere(t testing.TB, fake *notificationtest.Fake, user auth.Authenticatable, match func(schema.Notification) bool) {
	t.Helper()
	var notified []string
	for _, sent := range fake.Sent[discussion.Notification]() {
		delivery, ok := sent.Message[discussion.Delivery]()
		if !ok || !sent.To(user) {
			continue
		}
		if match(delivery.Notification) {
			return
		}
		notified = append(notified, encoded(delivery.Notification))
	}
	t.Errorf("no discussion's notification to user %s matches; theirs were: %s", user.AuthIdentifier(), notificationsListed(notified))
}

// AssertDiscussionNotNotified fails t when a message of a discussion
// notified user.
func AssertDiscussionNotNotified(t testing.TB, fake *notificationtest.Fake, user auth.Authenticatable) {
	t.Helper()
	var notified []string
	for _, sent := range fake.Sent[discussion.Notification]() {
		if delivery, ok := sent.Message[discussion.Delivery](); ok && sent.To(user) {
			notified = append(notified, encoded(delivery.Notification))
		}
	}
	if len(notified) > 0 {
		t.Errorf("a discussion notified user %s: %s", user.AuthIdentifier(), notificationsListed(notified))
	}
}

// DeliverDiscussionNotification delivers the first discussion's
// notification that was queued to user, as the queue's worker does, which
// checks again that they may open the panel and read the discussion: it
// stores the notification in their database notifications, or drops it when
// they have lost access since. In a panel that mails the notification, it
// then dispatches its SendDiscussionEmail, which a test runs at once unless
// it fakes the queue. It fails t when none was queued to user, and returns
// the delivery's error, as when the panel has no discussions.
func DeliverDiscussionNotification[U auth.Authenticatable](t testing.TB, ctx context.Context, fake *notificationtest.Fake, user *U) error {
	t.Helper()
	for _, sent := range fake.Sent[discussion.Notification]() {
		if delivery, ok := sent.Message[discussion.Delivery](); ok && sent.To(user) {
			return discussion.Deliver(ctx, (*user).AuthIdentifier(), delivery)
		}
	}
	t.Fatalf("no discussion's notification was queued to user %s", (*user).AuthIdentifier())

	return nil
}

// AssertDiscussionBroadcast fails t unless a message of the discussion of
// the record of the resource slug whose primary key is key changed, on the
// record's channel, private-halogen.{panel}.{resource}.{key}, with the
// message's ID alone, through Laravel's broadcast fake.
func AssertDiscussionBroadcast(t testing.TB, fake *broadcasttest.Fake, slug string, key any) {
	t.Helper()
	suffix := "." + strings.ReplaceAll(slug, "/", ";") + "." + keyString(key)
	var heard []string
	for _, sent := range fake.Named("DiscussionChanged") {
		onRecord := slices.ContainsFunc(sent.Channels, func(channel broadcast.Channel) bool {
			name := channel.String()
			return strings.HasPrefix(name, "private-halogen.") && strings.HasSuffix(name, suffix)
		})
		payload := sent.Payload()
		if _, isID := payload["message"].(string); onRecord && len(payload) == 1 && isID {
			return
		}
		heard = append(heard, string(sent.Data))
	}
	t.Errorf("no DiscussionChanged went out on the channel of the %s record %v with the message's ID alone; the discussions' broadcasts were: %s", slug, key, notificationsListed(heard))
}

// AssertDiscussionMailed fails t unless a discussion's notification was
// mailed to user's address, through Laravel's mail fake.
func AssertDiscussionMailed(t testing.TB, fake *mailtest.Fake, user mail.Recipient) {
	t.Helper()
	address := user.MailAddress().Email
	var mailed []string
	for _, sent := range fake.Sent[halogen.DiscussionEmail]() {
		if sent.HasTo(address) {
			return
		}
		for _, to := range sent.To {
			mailed = append(mailed, to.Email)
		}
	}
	t.Errorf("no discussion's notification was mailed to %s; they were mailed to: %s", address, notificationsListed(mailed))
}

// AssertDiscussionNotMailed fails t when a discussion's notification was
// mailed to user's address.
func AssertDiscussionNotMailed(t testing.TB, fake *mailtest.Fake, user mail.Recipient) {
	t.Helper()
	address := user.MailAddress().Email
	for _, sent := range fake.Sent[halogen.DiscussionEmail]() {
		if sent.HasTo(address) {
			t.Errorf("a discussion's notification was mailed to %s: %q", address, sent.Subject)
		}
	}
}
