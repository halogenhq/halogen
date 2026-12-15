package halogen

import (
	"context"
	"encoding/json/jsontext"
	"net/http"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/notification"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/discussions"
	"halogenhq.dev/halogen/internal/discussion"
	"halogenhq.dev/halogen/internal/markdown"
	"halogenhq.dev/halogen/schema"
)

const (
	// discussionPage is how many messages a page of a discussion holds.
	discussionPage = 50
	// pickerLimit is how many users the mention picker offers at once.
	pickerLimit = 8
	// searchLimit is how many users that match the search the picker checks
	// for access, which keeps one search to a bounded number of checks.
	searchLimit = 50
	// searchLength is the longest search that the picker sends.
	searchLength = 100
	// discussionSegment is the segment of a context's discussion routes.
	discussionSegment = "discussion"
)

// discussionLimit is how many messages one user may post or edit a minute
// in one context type.
var discussionLimit = rate.PerMinute(30)

// threadQuery is the query string of a page of a discussion: the cursor of
// an older page, and the message that the reader saw last, which the unread
// count starts after.
type threadQuery struct {
	Before string `json:"before"`
	Seen   string `json:"seen"`
}

// mentionQuery is the mention picker's search.
type mentionQuery struct {
	Search string `json:"search"`
}

// messageInput is a message that a discussion's composer sends: its
// Markdown, the message that it replies to, and the keys of the users whom
// it mentions.
type messageInput struct {
	Body     string `json:"body"`
	ParentID string `json:"parentId"`
	Mentions []any  `json:"mentions"`
}

// discussionRoutes registers the routes of a record's discussion, which
// its sheet reads and writes as JSON, for a top-level resource with
// discussions: GET {record}/discussion, its newest messages or those before
// ?before=, and PATCH and DELETE {record}/discussion/{message}. The post and
// the mention picker share the shape of a record's other routes, which
// childRoutes registers through discussionChild.
func (p *Panel[U]) discussionRoutes(route *routing.Router, pages *resourcePages[U]) {
	if !p.hasRecordDiscussions(pages.resource) {
		return
	}
	in := func(handle func(*web.Request, func() (*discussionContext, error)) *web.Response) web.Handler {
		return func(r *web.Request) *web.Response {
			return handle(r, func() (*discussionContext, error) { return p.recordContext(r, pages.resource) })
		}
	}
	route.Get("/{record}/"+discussionSegment, in(p.thread)).Name("discussion.index")
	route.Patch("/{record}/"+discussionSegment+"/{message}", in(p.editMessage)).Name("discussion.update")
	route.Delete("/{record}/"+discussionSegment+"/{message}", in(p.deleteMessage)).Name("discussion.destroy")
}

// hasRecordDiscussions reports whether resource's records have discussions
// in the panel.
func (p *Panel[U]) hasRecordDiscussions(resource anyResource) bool {
	return p.discussions.store != nil && resource.hasDiscussions() && !resource.isNested()
}

// discussionChild answers a request to {record}/discussion that shares the
// shape of a record's other routes: POST {record}/discussion, which posts a
// message, and GET {record}/discussion/mentions, the mention picker.
func (p *Panel[U]) discussionChild(r *web.Request, pages *resourcePages[U], rest string) *web.Response {
	resolve := func() (*discussionContext, error) { return p.recordContext(r, pages.resource) }
	switch {
	case r.Method == http.MethodPost && rest == "":
		return p.postMessage(r, resolve)
	case r.Method == http.MethodGet && rest == "mentions":
		return p.mentionCandidates(r, resolve)
	}

	return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
}

// recordContext returns the discussion of resource's record that r's route
// names: a 404 when the user may not read it.
func (p *Panel[U]) recordContext(r *web.Request, resource anyResource) (*discussionContext, error) {
	discussed, err := p.recordDiscussion(r, resource, DiscussionKey{Route: r.PathValue("record")})
	if err == nil && discussed == nil {
		err = web.Errorf(http.StatusNotFound, "Not Found")
	}

	return discussed, err
}

// pageDiscussionRoutes registers the routes of page's discussion under its
// path: GET and POST {page}/discussion, the picker's GET
// {page}/discussion/mentions, and PATCH and DELETE
// {page}/discussion/{message}.
func (p *Panel[U]) pageDiscussionRoutes(route *routing.Router, page discussedPage) {
	if p.discussions.store == nil || !page.hasDiscussions() {
		return
	}
	in := func(handle func(*web.Request, func() (*discussionContext, error)) *web.Response) web.Handler {
		return func(r *web.Request) *web.Response {
			return handle(r, func() (*discussionContext, error) {
				discussed, err := p.currentPageDiscussion(r, page)
				if err == nil && discussed == nil {
					err = web.Errorf(http.StatusNotFound, "Not Found")
				}
				return discussed, err
			})
		}
	}
	path, name := "/"+page.pageSlug()+"/"+discussionSegment, dotted(page.pageSlug())+".discussion."
	route.Get(path, in(p.thread)).Name(name + "index")
	route.Post(path, in(p.postMessage)).Name(name + "store")
	route.Get(path+"/mentions", in(p.mentionCandidates)).Name(name + "mentions")
	route.Patch(path+"/{message}", in(p.editMessage)).Name(name + "update")
	route.Delete(path+"/{message}", in(p.deleteMessage)).Name(name + "destroy")
}

// thread answers a page of the discussion, a DiscussionThread: its newest
// messages, oldest first, or those before ?before=, with how many of the
// others' came after ?seen=.
func (p *Panel[U]) thread(r *web.Request, resolve func() (*discussionContext, error)) *web.Response {
	var query threadQuery
	if err := r.QueryInto(&query, rule.Field(&query.Before, rule.Max(26)), rule.Field(&query.Seen, rule.Max(26))); err != nil {
		return web.Fail(err)
	}
	discussed, err := resolve()
	if err != nil {
		return web.Fail(err)
	}
	store, ref := p.discussions.store, discussed.ref(p.path)
	page, err := store.Page(r, ref, query.Before, discussionPage+1)
	if err != nil {
		return web.Fail(err)
	}
	thread := schema.DiscussionThread{Messages: []schema.DiscussionMessage{}}
	if len(page) > discussionPage {
		page = page[:discussionPage]
		thread.Before = &page[len(page)-1].ID
	}
	user := auth.User[U](r)
	if thread.Unread, err = store.Unread(r, ref, user, query.Seen); err != nil {
		return web.Fail(err)
	}
	reader := (*user).AuthIdentifier()
	for _, stored := range slices.Backward(page) {
		message, err := p.message(reader, discussed, stored)
		if err != nil {
			return web.Fail(err)
		}
		thread.Messages = append(thread.Messages, message)
	}
	if discussed.canPost {
		thread.CanPost = new(true)
	}

	return noStore(web.JSON(thread))
}

// postMessage posts a message, or a reply, in the discussion, and answers
// 201 with a DiscussionPosted. A reply to a reply joins its thread, which
// stays one level deep, and a reply to a message that is gone is a 422. The
// message notifies the users it mentions who may read the discussion, and
// a reply the thread's participants.
func (p *Panel[U]) postMessage(r *web.Request, resolve func() (*discussionContext, error)) *web.Response {
	var input messageInput
	if err := r.ValidateInto(&input,
		rule.Field(&input.Body, rule.Required, rule.Max(10000)),
		rule.Field(&input.ParentID, rule.Max(26)),
	); err != nil {
		return web.Fail(err)
	}
	discussed, err := resolve()
	if err != nil {
		return web.Fail(err)
	}
	if !discussed.canPost {
		return web.Fail(web.Errorf(http.StatusForbidden, "Forbidden"))
	}
	user := auth.User[U](r)
	if err := p.throttleDiscussion(r, user, discussed); err != nil {
		return web.Fail(err)
	}
	store, ref := p.discussions.store, discussed.ref(p.path)
	parent := ""
	if input.ParentID != "" {
		replied, err := store.Find(r, ref, input.ParentID)
		if err != nil {
			return web.Fail(err)
		}
		if replied == nil || replied.DeletedAt != nil {
			return web.Fail(web.Errorf(http.StatusUnprocessableEntity, "%s", p.trans(r, "discussions.reply_gone", nil)))
		}
		parent = replied.ID
		if replied.Parent != "" {
			parent = replied.Parent
		}
	}
	author := (*user).AuthIdentifier()
	mentions := discussion.Mentions(input.Mentions)
	mentioned, notified, err := p.readers(r, user, discussed, mentions)
	if err != nil {
		return web.Fail(err)
	}
	id, err := store.Post(r, discussions.NewMessage{Author: author, Context: ref, Parent: parent, Body: input.Body, Mentions: notified})
	if err != nil {
		return web.Fail(err)
	}
	if err := p.notifyDiscussion(r, user, discussed, mentioned, DiscussionReasonMention, input.Body); err != nil {
		return web.Fail(err)
	}
	if parent != "" {
		replied, err := p.repliedParticipants(r, discussed, parent, author, notified)
		if err != nil {
			return web.Fail(err)
		}
		if err := p.notifyDiscussion(r, user, discussed, replied, DiscussionReasonReply, input.Body); err != nil {
			return web.Fail(err)
		}
	}
	p.announceMessage(r, discussed, id)
	posted, err := p.posted(r, discussed, id, author, mentions, notified)
	if err != nil {
		return web.Fail(err)
	}

	return noStore(web.Created(posted))
}

// repliedParticipants returns the participants of thread whom a reply
// notifies: those who may read the discussion, but its author and those
// whom it mentioned.
func (p *Panel[U]) repliedParticipants(ctx context.Context, discussed *discussionContext, thread, author string, notified []jsontext.Value) ([]U, error) {
	participants, err := p.discussions.store.Participants(ctx, discussed.ref(p.path), thread)
	if err != nil {
		return nil, err
	}
	var replied []U
	for i := range participants {
		key := participants[i].AuthIdentifier()
		if key == author || slices.ContainsFunc(notified, func(mention jsontext.Value) bool { return discussion.MentionText(mention) == key }) {
			continue
		}
		readable, err := p.mayRead(ctx, &participants[i], discussed)
		if err != nil {
			return nil, err
		}
		if readable {
			replied = append(replied, participants[i])
		}
	}

	return replied, nil
}

// editMessage edits a message of the discussion, its author's or a
// moderator's, and answers its DiscussionPosted. Only a mention that the
// edit adds notifies, so that fixing a typo notifies nobody twice.
func (p *Panel[U]) editMessage(r *web.Request, resolve func() (*discussionContext, error)) *web.Response {
	var input messageInput
	if err := r.ValidateInto(&input, rule.Field(&input.Body, rule.Required, rule.Max(10000))); err != nil {
		return web.Fail(err)
	}
	discussed, err := resolve()
	if err != nil {
		return web.Fail(err)
	}
	user := auth.User[U](r)
	author := (*user).AuthIdentifier()
	id := r.PathValue("message")
	stored, err := p.writableMessage(r, discussed, id, author)
	if err != nil {
		return web.Fail(err)
	}
	if err := p.throttleDiscussion(r, user, discussed); err != nil {
		return web.Fail(err)
	}
	mentions := discussion.Mentions(input.Mentions)
	mentioned, notified, err := p.readers(r, user, discussed, mentions)
	if err != nil {
		return web.Fail(err)
	}
	if err := p.discussions.store.Edit(r, id, input.Body, notified); err != nil {
		return web.Fail(err)
	}
	var added []U
	for i, key := range notified {
		if !slices.ContainsFunc(stored.Mentions, func(was jsontext.Value) bool { return discussion.MentionText(was) == discussion.MentionText(key) }) {
			added = append(added, mentioned[i])
		}
	}
	if err := p.notifyDiscussion(r, user, discussed, added, DiscussionReasonMention, input.Body); err != nil {
		return web.Fail(err)
	}
	p.announceMessage(r, discussed, id)
	posted, err := p.posted(r, discussed, id, author, mentions, notified)
	if err != nil {
		return web.Fail(err)
	}

	return noStore(web.JSON(posted))
}

// deleteMessage deletes a message of the discussion, its author's or a
// moderator's, which keeps its place among its replies, and answers 204.
func (p *Panel[U]) deleteMessage(r *web.Request, resolve func() (*discussionContext, error)) *web.Response {
	discussed, err := resolve()
	if err != nil {
		return web.Fail(err)
	}
	id := r.PathValue("message")
	if _, err := p.writableMessage(r, discussed, id, auth.ID(r)); err != nil {
		return web.Fail(err)
	}
	if err := p.discussions.store.Delete(r, id); err != nil {
		return web.Fail(err)
	}
	p.announceMessage(r, discussed, id)

	return web.NoContent()
}

// mentionCandidates answers the users whom the discussion may mention: at
// most pickerLimit of those whose searched columns contain ?search= and who
// may read the discussion, the author aside, each checked through the
// policy.
func (p *Panel[U]) mentionCandidates(r *web.Request, resolve func() (*discussionContext, error)) *web.Response {
	var query mentionQuery
	if err := r.QueryInto(&query, rule.Field(&query.Search, rule.Max(searchLength))); err != nil {
		return web.Fail(err)
	}
	discussed, err := resolve()
	if err != nil {
		return web.Fail(err)
	}
	if !discussed.canPost {
		return web.Fail(web.Errorf(http.StatusForbidden, "Forbidden"))
	}
	search := strings.TrimSpace(query.Search)
	if runes := []rune(search); len(runes) > searchLength {
		search = string(runes[:searchLength])
	}
	found, err := p.discussions.store.SearchUsers(r, search, searchLimit)
	if err != nil {
		return web.Fail(err)
	}
	author := auth.ID(r)
	offered := []schema.DiscussionUser{}
	for i := range found {
		if len(offered) == pickerLimit {
			break
		}
		if found[i].AuthIdentifier() == author {
			continue
		}
		readable, err := p.mayRead(r, &found[i], discussed)
		if err != nil {
			return web.Fail(err)
		}
		if !readable {
			continue
		}
		shown, err := p.discussionUser(&found[i])
		if err != nil {
			return web.Fail(err)
		}
		offered = append(offered, shown)
	}

	return noStore(web.JSON(offered))
}

// readers returns the users among keys who may read the discussion, the
// author aside, each once, and their keys, as the message stores them.
func (p *Panel[U]) readers(ctx context.Context, author *U, discussed *discussionContext, keys []jsontext.Value) ([]U, []jsontext.Value, error) {
	wanted := discussion.DistinctMentions(keys, (*author).AuthIdentifier())
	if len(wanted) == 0 {
		return nil, []jsontext.Value{}, nil
	}
	texts := make([]string, len(wanted))
	for i, key := range wanted {
		texts[i] = discussion.MentionText(key)
	}
	found, err := p.discussions.store.Users(ctx, texts)
	if err != nil {
		return nil, nil, err
	}
	var readers []U
	notified := []jsontext.Value{}
	for i := range found {
		readable, err := p.mayRead(ctx, &found[i], discussed)
		if err != nil {
			return nil, nil, err
		}
		if readable {
			readers = append(readers, found[i])
			notified = append(notified, discussion.UserKey(found[i].AuthIdentifier()))
		}
	}

	return readers, notified, nil
}

// writableMessage returns the message id of the discussion, which author
// wrote or the reader moderates: a 404 when the discussion has no such
// message, or it was deleted, and a 403 when it isn't theirs.
func (p *Panel[U]) writableMessage(ctx context.Context, discussed *discussionContext, id, author string) (*discussions.StoredMessage[U], error) {
	stored, err := p.discussions.store.Find(ctx, discussed.ref(p.path), id)
	if err != nil {
		return nil, err
	}
	if stored == nil || stored.DeletedAt != nil {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	if !isAuthor(stored, author) && !discussed.canModerate {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return stored, nil
}

// posted returns the message id as its author sees it, with the mentions
// among mentioned that notified doesn't hold.
func (p *Panel[U]) posted(ctx context.Context, discussed *discussionContext, id, author string, mentioned, notified []jsontext.Value) (schema.DiscussionPosted, error) {
	stored, err := p.discussions.store.Find(ctx, discussed.ref(p.path), id)
	if err != nil {
		return schema.DiscussionPosted{}, err
	}
	if stored == nil {
		return schema.DiscussionPosted{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	message, err := p.message(author, discussed, *stored)
	if err != nil {
		return schema.DiscussionPosted{}, err
	}
	unnotified := []schema.RecordKey{}
	for _, key := range discussion.UnnotifiedMentions(mentioned, notified, author) {
		unnotified = append(unnotified, discussion.MentionKey(key))
	}

	return schema.DiscussionPosted{Message: message, Unnotified: unnotified}, nil
}

// message returns stored as the user whose key is reader sees it.
func (p *Panel[U]) message(reader string, discussed *discussionContext, stored discussions.StoredMessage[U]) (schema.DiscussionMessage, error) {
	isOwn := isAuthor(&stored, reader)
	deleted := stored.DeletedAt != nil
	canEdit := !deleted && (isOwn || discussed.canModerate)
	message := schema.DiscussionMessage{ID: stored.ID, CreatedAt: discussion.Timestamp(stored.CreatedAt)}
	if stored.Parent != "" {
		message.ParentID = &stored.Parent
	}
	if stored.Author != nil {
		author, err := p.discussionUser(stored.Author)
		if err != nil {
			return schema.DiscussionMessage{}, err
		}
		message.Author = &author
	}
	if isOwn {
		message.IsOwn = new(true)
	}
	if !deleted {
		message.BodyHTML = markdown.Message(stored.Body)
	}
	if canEdit {
		message.Body = &stored.Body
		message.CanEdit, message.CanDelete = new(true), new(true)
	}
	if stored.EditedAt != nil {
		message.EditedAt = new(discussion.Timestamp(*stored.EditedAt))
	}
	if deleted {
		message.Deleted = new(true)
	}

	return message, nil
}

// discussionUser returns user as a discussion shows them: their key, name
// and avatar, never their email address.
func (p *Panel[U]) discussionUser(user *U) (schema.DiscussionUser, error) {
	shown, err := p.panelUser(user)

	return schema.DiscussionUser{ID: shown.ID, Name: shown.Name, AvatarURL: shown.AvatarURL}, err
}

// notifyDiscussion queues the notification of body, by author in the
// discussion, to users, each of whom the delivery checks again.
func (p *Panel[U]) notifyDiscussion(r *web.Request, author *U, discussed *discussionContext, users []U, reason DiscussionReason, body string) error {
	if len(users) == 0 {
		return nil
	}
	shown, err := p.panelUser(author)
	if err != nil {
		return err
	}
	key := "discussions.notifications.mentioned"
	if reason == DiscussionReasonReply {
		key = "discussions.notifications.replied"
	}
	title := p.trans(r, key, map[string]string{"name": shown.Name, "title": discussed.title})
	toast := NewNotification(title).
		Body(discussion.Excerpt(body)).
		Icon(schema.IconMessageCircle).
		Actions(NewNotificationAction(p.trans(r, "discussions.notifications.open", nil)).URL(discussed.link)).
		Toast()
	delivery := discussion.Delivery{Panel: p.id, ContextType: discussed.contextType, ContextKey: discussed.key, Reason: string(reason), Notification: toast}
	if discussed.tenant != "" {
		delivery.Tenant = &discussed.tenant
	}
	notifiables := make([]any, len(users))
	for i := range users {
		notifiables[i] = users[i]
	}

	return notification.Queue[any](r, discussion.Notification{Delivery: delivery}, notifiables...)
}

// throttleDiscussion counts a post or an edit of user's in the discussion's
// context type, and refuses one past discussionLimit.
func (p *Panel[U]) throttleDiscussion(r *web.Request, user *U, discussed *discussionContext) error {
	_, err := rate.Attempt(r, "halogen.discussion:"+(*user).AuthIdentifier()+":"+discussed.contextType, discussionLimit)

	return err
}

// isAuthor reports whether the user whose key is user wrote stored.
func isAuthor[U auth.Authenticatable](stored *discussions.StoredMessage[U], user string) bool {
	return stored.Author != nil && (*stored.Author).AuthIdentifier() == user
}

// noStore keeps the browser from caching response.
func noStore(response *web.Response) *web.Response {
	return response.WithHeader("Cache-Control", "no-store")
}
