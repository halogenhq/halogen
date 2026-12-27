package halogen_test

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"slices"
	"strconv"
	"strings"
	"sync"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/notification"
	"go.laravel.com/notificationtest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/discussions"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

// A store that keeps its messages elsewhere than in a table, over the staffers 1 to 9.
type memoryDiscussions struct {
	mu       sync.Mutex
	messages []memoryMessage
}

type memoryMessage struct {
	context discussions.ContextRef
	discussions.StoredMessage[staffer]
}

func (m *memoryDiscussions) Post(_ context.Context, message discussions.Message) (string, error) {
	m.mu.Lock()
	defer m.mu.Unlock()
	id := fmt.Sprintf("01J%023d", len(m.messages)+1)
	author, _ := strconv.ParseInt(message.Author, 10, 64)
	m.messages = append(m.messages, memoryMessage{context: message.Context, StoredMessage: discussions.StoredMessage[staffer]{
		ID: id, Parent: message.Parent, Author: &staffer{ID: author}, Body: message.Body, Mentions: message.Mentions, CreatedAt: time.Now(),
	}})

	return id, nil
}

func (m *memoryDiscussions) in(ref discussions.ContextRef) []discussions.StoredMessage[staffer] {
	m.mu.Lock()
	defer m.mu.Unlock()
	var found []discussions.StoredMessage[staffer]
	for _, message := range m.messages {
		if message.context == ref {
			found = append(found, message.StoredMessage)
		}
	}
	slices.SortFunc(found, func(a, b discussions.StoredMessage[staffer]) int { return cmp.Compare(b.ID, a.ID) })

	return found
}

func (m *memoryDiscussions) Page(_ context.Context, ref discussions.ContextRef, before string, limit int) ([]discussions.StoredMessage[staffer], error) {
	page := slices.DeleteFunc(m.in(ref), func(message discussions.StoredMessage[staffer]) bool { return before != "" && message.ID >= before })

	return page[:min(limit, len(page))], nil
}

func (m *memoryDiscussions) Find(_ context.Context, ref discussions.ContextRef, id string) (*discussions.StoredMessage[staffer], error) {
	for _, message := range m.in(ref) {
		if message.ID == id {
			return &message, nil
		}
	}

	return nil, nil
}

func (m *memoryDiscussions) change(id string, change func(message *discussions.StoredMessage[staffer])) {
	m.mu.Lock()
	defer m.mu.Unlock()
	for i := range m.messages {
		if m.messages[i].ID == id {
			change(&m.messages[i].StoredMessage)
		}
	}
}

func (m *memoryDiscussions) Edit(_ context.Context, id, body string, mentions []jsontext.Value) error {
	m.change(id, func(message *discussions.StoredMessage[staffer]) {
		message.Body, message.Mentions, message.EditedAt = body, mentions, new(time.Now())
	})

	return nil
}

func (m *memoryDiscussions) Delete(_ context.Context, id string) error {
	m.change(id, func(message *discussions.StoredMessage[staffer]) { message.DeletedAt = new(time.Now()) })

	return nil
}

func (m *memoryDiscussions) Latest(_ context.Context, ref discussions.ContextRef) (string, error) {
	for _, message := range m.in(ref) {
		if message.DeletedAt == nil {
			return message.ID, nil
		}
	}

	return "", nil
}

func (m *memoryDiscussions) Unread(_ context.Context, ref discussions.ContextRef, reader *staffer, seen string) (int64, error) {
	var unread int64
	for _, message := range m.in(ref) {
		if message.DeletedAt == nil && message.Author.ID != reader.ID && message.ID > seen {
			unread++
		}
	}

	return unread, nil
}

func (m *memoryDiscussions) Participants(_ context.Context, ref discussions.ContextRef, thread string) ([]staffer, error) {
	var authors []staffer
	for _, message := range m.in(ref) {
		if (message.ID == thread || message.Parent == thread) && !slices.Contains(authors, *message.Author) {
			authors = append(authors, *message.Author)
		}
	}

	return authors, nil
}

func (m *memoryDiscussions) Users(_ context.Context, keys []string) ([]staffer, error) {
	var users []staffer
	for _, key := range keys {
		if id, err := strconv.ParseInt(key, 10, 64); err == nil && id >= 1 && id <= 9 {
			users = append(users, staffer{ID: id, Email: fmt.Sprintf("staff%d@example.com", id)})
		}
	}

	return users, nil
}

func (m *memoryDiscussions) SearchUsers(ctx context.Context, search string, limit int) ([]staffer, error) {
	all, _ := m.Users(ctx, []string{"1", "2", "3", "4", "5", "6", "7", "8", "9"})
	found := slices.DeleteFunc(all, func(user staffer) bool { return !strings.Contains(user.Email, search) })

	return found[:min(limit, len(found))], nil
}

func (m *memoryDiscussions) Keys(context.Context, string, string) ([]string, error) { return nil, nil }

func (m *memoryDiscussions) Forget(context.Context, string, string, []string) (int64, error) {
	return 0, nil
}

// Nobody asks the assistant in a page's discussion.
func (m *memoryDiscussions) ForgetMessage(context.Context, string) error {
	return errors.ErrUnsupported
}

func (m *memoryDiscussions) StartAnswer(context.Context, discussions.Answer) (string, error) {
	return "", errors.ErrUnsupported
}

func (m *memoryDiscussions) CompleteAnswer(context.Context, string, string, schema.DiscussionAnswerRead) (bool, error) {
	return false, errors.ErrUnsupported
}

func (m *memoryDiscussions) FailAnswer(context.Context, string) (bool, error) {
	return false, errors.ErrUnsupported
}

func (m *memoryDiscussions) IsAnswering(context.Context, discussions.ContextRef) (bool, error) {
	return false, nil
}

func (m *memoryDiscussions) HasTable(context.Context) (bool, error) { return true, nil }

func below(limit int64) func() auth.Ability[staffer] {
	return func() auth.Ability[staffer] {
		return func(_ context.Context, user *staffer) error { return auth.Allow(user.ID < limit) }
	}
}

// The staffers below 5 open and discuss it, and the staffer 1 moderates.
type planning struct {
	Note string `json:"note"`
}

// Two panels, at admin and write, share the store.
func planningPanels(t *testing.T, store *memoryDiscussions) (func(who staffer) *webtest.Client, *notificationtest.Fake) {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	notifications := databasenotifications.New("notifications")
	page := func() *halogen.Page[planning, staffer] {
		return halogen.NewPage[planning]("Planning", below(5)).
			Form(func(p *planning) *form.Form { return form.New(form.NewTextInput(&p.Note)) }).
			Discussions().
			ModerateDiscussionFor(below(2))
	}
	panel := func(id string) *halogen.Panel[staffer] {
		return halogen.NewPanel(id, below(10)).Renderer(renderer).DatabaseNotifications(notifications).Discussions(store).Pages(page())
	}
	client := laraveltest.New(t, laravel.Options{
		Packages:             []laravel.Package{panel("admin"), panel("write")},
		NotificationChannels: []notification.Channel{discussions.NewChannel()},
	})
	fake := notificationtest.New(client)

	return func(who staffer) *webtest.Client {
		return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &who) })
	}, fake
}

func TestAPagesDiscussionIsEachPanelsOwnAndItsModeratorsToKeep(t *testing.T) {
	store := &memoryDiscussions{}
	as, notifications := planningPanels(t, store)

	posted := halogentest.ReadDiscussionPosted(t, halogentest.PostPageMessage(as(staffer{ID: 2}), "/admin/planning",
		halogentest.NewMessageInput("Lead with the WebAssembly piece?").Mention(staffer{ID: 3}).Mention(staffer{ID: 7})).AssertCreated())
	if len(posted.Unnotified) != 1 || posted.Unnotified[0].String() != "7" {
		t.Errorf("the message didn't notify %v", posted.Unnotified)
	}
	halogentest.AssertDiscussionNotified(t, notifications, staffer{ID: 3})
	halogentest.AssertDiscussionNotNotified(t, notifications, staffer{ID: 7})

	if thread := halogentest.ReadDiscussionThread(t, halogentest.PageDiscussion(as(staffer{ID: 3}), "/admin/planning").AssertOK()); len(thread.Messages) != 1 || thread.Unread != 1 {
		t.Errorf("the admin panel's thread reads %+v", thread)
	}
	if thread := halogentest.ReadDiscussionThread(t, halogentest.PageDiscussion(as(staffer{ID: 3}), "/write/planning").AssertOK()); len(thread.Messages) != 0 {
		t.Errorf("the write panel's thread holds the admin panel's messages: %+v", thread)
	}

	message := "/admin/planning/discussion/" + posted.Message.ID
	as(staffer{ID: 3}).PatchJSON(message, map[string]any{"body": "Mine now"}).AssertForbidden()
	as(staffer{ID: 1}).PatchJSON(message, map[string]any{"body": "Lead with Rust?"}).AssertOK().AssertJSONPath("message.body", "Lead with Rust?")
	as(staffer{ID: 1}).DeleteJSON(message).AssertNoContent()
	as(staffer{ID: 1}).DeleteJSON(message).AssertNotFound()
	halogentest.PageDiscussion(as(staffer{ID: 7}), "/admin/planning").AssertNotFound()
}

func TestAPagesDiscussionPropPointsAtItsThreadAndPollsWithoutABroadcastServer(t *testing.T) {
	as, _ := planningPanels(t, &memoryDiscussions{})

	page := as(staffer{ID: 2}).Get("/admin/planning").AssertOK().
		AssertProp("discussion.canPost", true).
		AssertProp("discussion.pollingInterval", float64(10))
	if url := page.Prop[string]("discussion.url"); !strings.HasSuffix(url, "/admin/planning/discussion") {
		t.Errorf("the page's discussion answers at %s", url)
	}
	users := halogentest.ReadMentionCandidates(t, halogentest.MentionCandidates(as(staffer{ID: 2}), "/admin/planning", "staff").AssertOK())
	var offered []string
	for _, user := range users {
		offered = append(offered, user.ID.String())
	}
	if want := []string{"1", "3", "4"}; !slices.Equal(offered, want) {
		t.Errorf("the picker offers %v, not %v", offered, want)
	}
}
