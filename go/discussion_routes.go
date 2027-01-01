package halogen

import (
	"context"
	"encoding/json/jsontext"
	"net/http"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/notification"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/discussions"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/discussion"
	"halogenhq.dev/halogen/internal/markdown"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

const (
	discussionPage = 50
	pickerLimit    = 8
	// Each is checked for access, so this bounds the checks of one search.
	searchLimit       = 50
	searchLength      = 100
	discussionSegment = "discussion"
)

// A minute, for one user in one context type.
var discussionLimit = rate.PerMinute(30)

type threadQuery struct {
	Before string `json:"before"`
	Seen   string `json:"seen"`
}

type mentionQuery struct {
	Search string `json:"search"`
}

type messageInput struct {
	Body     string `json:"body"`
	ParentID string `json:"parentId"`
	Mentions []any  `json:"mentions"`
	// Whether the assistant answers it. An edit asks nothing.
	AsksAssistant bool `json:"asksAssistant"`
}

// childRoutes registers the post and the mention picker, which share the shape of a record's other routes.
func (p *panel) discussionRoutes(route *routing.Router, pages *resourcePages) {
	if !p.discusses(pages.resource) {
		return
	}
	in := func(handle func(*web.Request, func() (*discussionContext, error)) *web.Response) web.Handler {
		return func(r *web.Request) *web.Response {
			return handle(r, func() (*discussionContext, error) { return p.routedDiscussion(r, pages.resource) })
		}
	}
	route = reading(route)
	route.Get("/{record}/"+discussionSegment, in(p.thread)).Name("discussion.index")
	route.Patch("/{record}/"+discussionSegment+"/{message}", in(p.editMessage)).Name("discussion.update")
	route.Delete("/{record}/"+discussionSegment+"/{message}", in(p.deleteMessage)).Name("discussion.destroy")
	route.Post("/{record}/"+discussionSegment+"/{message}/answer", in(p.askAgain)).Name("discussion.answer")
	route.Post("/{record}/"+discussionSegment+"/{message}/mute", in(p.muteThread)).Name("discussion.mute")
	route.Delete("/{record}/"+discussionSegment+"/{message}/mute", in(p.muteThread)).Name("discussion.unmute")
}

// A record's discussion shares its post and its mention picker with the routes of the nested resources' pages, and
// writes nothing to the session.
func isDiscussion(r *web.Request) bool {
	return r.PathValue("child") == discussionSegment || r.PathValue("downloads") == discussionSegment
}

func (p *panel) discussionChild(r *web.Request, pages *resourcePages, rest string) *web.Response {
	resolve := func() (*discussionContext, error) { return p.routedDiscussion(r, pages.resource) }
	switch {
	case r.Method == http.MethodPost && rest == "":
		return p.postMessage(r, resolve)
	case r.Method == http.MethodGet && rest == "mentions":
		return p.mentionCandidates(r, resolve)
	}

	return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
}

func (p *panel) routedDiscussion(r *web.Request, resource *resource) (*discussionContext, error) {
	discussed, err := p.recordDiscussion(r, resource, discussionKey{Route: r.PathValue("record")})
	if err == nil && discussed == nil {
		err = web.Errorf(http.StatusNotFound, "Not Found")
	}

	return discussed, err
}

func (p *panel) pageDiscussionRoutes(route *routing.Router, page *schemaPage) {
	if p.discussions.store == nil || !page.discussions {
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
	route = reading(route)
	path, name := "/"+page.path()+"/"+discussionSegment, dotted(page.path())+".discussion."
	route.Get(path, in(p.thread)).Name(name + "index")
	route.Post(path, in(p.postMessage)).Name(name + "store")
	route.Get(path+"/mentions", in(p.mentionCandidates)).Name(name + "mentions")
	route.Patch(path+"/{message}", in(p.editMessage)).Name(name + "update")
	route.Delete(path+"/{message}", in(p.deleteMessage)).Name(name + "destroy")
	route.Post(path+"/{message}/mute", in(p.muteThread)).Name(name + "mute")
	route.Delete(path+"/{message}/mute", in(p.muteThread)).Name(name + "unmute")
}

func (p *panel) thread(r *web.Request, resolve func() (*discussionContext, error)) *web.Response {
	var query threadQuery
	if err := r.QueryInto(&query, rule.Field(&query.Before, rule.Max(26)), rule.Field(&query.Seen, rule.Max(26))); err != nil {
		return web.Fail(err)
	}
	discussed, err := resolve()
	if err != nil {
		return web.Fail(err)
	}
	store, ref := p.discussions.store, discussed.ref(p.rowsPath())
	page, err := store.page(r, ref, query.Before, discussionPage+1)
	if err != nil {
		return web.Fail(err)
	}
	thread := schema.DiscussionThread{Messages: []schema.DiscussionMessage{}}
	if len(page) > discussionPage {
		page = page[:discussionPage]
		thread.Before = &page[len(page)-1].id
	}
	user := p.users.Current(r)
	if thread.Unread, err = store.unread(r, ref, user, query.Seen); err != nil {
		return web.Fail(err)
	}
	reader := user.AuthIdentifier()
	var muted []string
	if p.discussions.mutes != nil {
		var threads []string
		for i := range page {
			if page[i].parent == "" {
				threads = append(threads, page[i].id)
			}
		}
		if muted, err = p.discussions.mutes.Muted(r, reader, ref.Panel, threads); err != nil {
			return web.Fail(err)
		}
	}
	for _, stored := range slices.Backward(page) {
		if !stored.isSeenBy(reader) {
			continue
		}
		message, err := p.message(r, reader, discussed, stored)
		if err != nil {
			return web.Fail(err)
		}
		if p.discussions.mutes != nil && stored.parent == "" {
			message.IsMuted = new(slices.Contains(muted, stored.id))
		}
		thread.Messages = append(thread.Messages, message)
	}
	if discussed.canPost {
		thread.CanPost = new(true)
	}
	if p.mayAsk(r, discussed) {
		thread.Assistant = &schema.DiscussionAssistant{Reads: discussed.reads(r, p)}
		answering, err := store.IsAnswering(r, ref)
		if err != nil {
			return web.Fail(err)
		}
		if answering {
			thread.Assistant.IsAnswering = new(true)
		}
	}

	return noStore(web.JSON(thread))
}

// A reply to a reply joins its thread, which stays one level deep.
func (p *panel) postMessage(r *web.Request, resolve func() (*discussionContext, error)) *web.Response {
	var input messageInput
	if err := r.ValidateInto(&input, validate.Worded(
		rule.Field(&input.Body, rule.Required, rule.Max(10000)),
		rule.Field(&input.ParentID, rule.Max(26)),
	)...); err != nil {
		return web.Fail(err)
	}
	discussed, err := resolve()
	if err != nil {
		return web.Fail(err)
	}
	if !discussed.canPost || input.AsksAssistant && !p.mayAsk(r, discussed) {
		return web.Fail(web.Errorf(http.StatusForbidden, "Forbidden"))
	}
	user := p.users.Current(r)
	if err := p.throttleDiscussion(r, user, discussed); err != nil {
		return web.Fail(err)
	}
	if input.AsksAssistant {
		if refused, err := p.admitQuestion(r, discussed); err != nil {
			return web.Fail(err)
		} else if refused != nil {
			return refused
		}
	}
	store, ref := p.discussions.store, discussed.ref(p.rowsPath())
	parent := ""
	if input.ParentID != "" {
		replied, err := store.find(r, ref, input.ParentID)
		if err != nil {
			return web.Fail(err)
		}
		if replied == nil || replied.deletedAt != nil {
			return web.Fail(web.Errorf(http.StatusUnprocessableEntity, "%s", p.trans(r, "discussions.reply_gone", nil)))
		}
		parent = replied.id
		if replied.parent != "" {
			parent = replied.parent
		}
	}
	author := user.AuthIdentifier()
	mentions := discussion.Mentions(input.Mentions)
	mentioned, notified, err := p.readers(r, user, discussed, mentions)
	if err != nil {
		return web.Fail(err)
	}
	message := discussions.Message{Author: author, Context: ref, Parent: parent, Body: input.Body, Mentions: notified}
	id, answer := "", ""
	if input.AsksAssistant {
		id, answer, err = p.postQuestion(r, discussed, message)
	} else {
		id, err = store.Post(r, message)
	}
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
	if answer != "" {
		if err := p.dispatchAnswer(r, discussed, answer); err != nil {
			return web.Fail(err)
		}
	}
	posted, err := p.posted(r, discussed, id, author, mentions, notified)
	if err != nil {
		return web.Fail(err)
	}

	return noStore(web.Created(posted))
}

func (p *panel) repliedParticipants(ctx context.Context, discussed *discussionContext, thread, author string, notified []jsontext.Value) ([]auth.Authenticatable, error) {
	participants, err := p.discussions.store.participants(ctx, discussed.ref(p.rowsPath()), thread)
	if err != nil {
		return nil, err
	}
	var replied []auth.Authenticatable
	for i := range participants {
		key := participants[i].AuthIdentifier()
		if key == author || slices.ContainsFunc(notified, func(mention jsontext.Value) bool { return discussion.MentionText(mention) == key }) {
			continue
		}
		muted, err := p.isMuted(ctx, key, thread)
		if err != nil {
			return nil, err
		}
		if muted {
			continue
		}
		readable, err := p.mayRead(ctx, participants[i], discussed)
		if err != nil {
			return nil, err
		}
		if readable {
			replied = append(replied, participants[i])
		}
	}

	return replied, nil
}

// Only a mention that the edit adds notifies, so that fixing a typo notifies nobody twice.
func (p *panel) editMessage(r *web.Request, resolve func() (*discussionContext, error)) *web.Response {
	var input messageInput
	if err := r.ValidateInto(&input, validate.Worded(rule.Field(&input.Body, rule.Required, rule.Max(10000)))...); err != nil {
		return web.Fail(err)
	}
	discussed, err := resolve()
	if err != nil {
		return web.Fail(err)
	}
	user := p.users.Current(r)
	author := user.AuthIdentifier()
	id := r.PathValue("message")
	stored, err := p.writableMessage(r, discussed, id, author)
	if err != nil {
		return web.Fail(err)
	}
	if stored.answer != nil {
		return web.Fail(web.Errorf(http.StatusForbidden, "Forbidden"))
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
	var added []auth.Authenticatable
	for i, key := range notified {
		if !slices.ContainsFunc(stored.mentions, func(was jsontext.Value) bool { return discussion.MentionText(was) == discussion.MentionText(key) }) {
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

func (p *panel) deleteMessage(r *web.Request, resolve func() (*discussionContext, error)) *web.Response {
	discussed, err := resolve()
	if err != nil {
		return web.Fail(err)
	}
	id := r.PathValue("message")
	stored, err := p.writableMessage(r, discussed, id, auth.ID(r))
	if err != nil {
		return web.Fail(err)
	}
	// An answer that never came leaves nothing.
	remove := p.discussions.store.Delete
	if stored.isUnfinished() {
		remove = p.discussions.store.ForgetMessage
	}
	if err := remove(r, id); err != nil {
		return web.Fail(err)
	}
	p.announceMessage(r, discussed, id)

	return web.NoContent()
}

func (p *panel) mentionCandidates(r *web.Request, resolve func() (*discussionContext, error)) *web.Response {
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
	search := bind.AskedText(query.Search)
	if runes := []rune(search); len(runes) > searchLength {
		search = string(runes[:searchLength])
	}
	found, err := p.discussions.store.searchUsers(r, search, searchLimit)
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
		readable, err := p.mayRead(r, found[i], discussed)
		if err != nil {
			return web.Fail(err)
		}
		if !readable {
			continue
		}
		shown, err := p.discussionUser(r, found[i])
		if err != nil {
			return web.Fail(err)
		}
		offered = append(offered, shown)
	}

	return noStore(web.JSON(offered))
}

func (p *panel) readers(ctx context.Context, author auth.Authenticatable, discussed *discussionContext, keys []jsontext.Value) ([]auth.Authenticatable, []jsontext.Value, error) {
	wanted := discussion.DistinctMentions(keys, author.AuthIdentifier())
	if len(wanted) == 0 {
		return nil, []jsontext.Value{}, nil
	}
	texts := make([]string, len(wanted))
	for i, key := range wanted {
		texts[i] = discussion.MentionText(key)
	}
	found, err := p.discussions.store.users(ctx, texts)
	if err != nil {
		return nil, nil, err
	}
	var readers []auth.Authenticatable
	notified := []jsontext.Value{}
	for i := range found {
		readable, err := p.mayRead(ctx, found[i], discussed)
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

func (p *panel) writableMessage(ctx context.Context, discussed *discussionContext, id, author string) (*storedMessage, error) {
	stored, err := p.discussions.store.find(ctx, discussed.ref(p.rowsPath()), id)
	if err != nil {
		return nil, err
	}
	if stored == nil || stored.deletedAt != nil || !stored.isSeenBy(author) {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	if !isAuthor(stored, author) && !discussed.canModerate {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return stored, nil
}

func (p *panel) posted(ctx context.Context, discussed *discussionContext, id, author string, mentioned, notified []jsontext.Value) (schema.DiscussionPosted, error) {
	stored, err := p.discussions.store.find(ctx, discussed.ref(p.rowsPath()), id)
	if err != nil {
		return schema.DiscussionPosted{}, err
	}
	if stored == nil {
		return schema.DiscussionPosted{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	message, err := p.message(ctx, author, discussed, *stored)
	if err != nil {
		return schema.DiscussionPosted{}, err
	}
	if p.discussions.mutes != nil && stored.parent == "" {
		muted, err := p.isMuted(ctx, author, stored.id)
		if err != nil {
			return schema.DiscussionPosted{}, err
		}
		message.IsMuted = &muted
	}
	unnotified := []schema.RecordKey{}
	for _, key := range discussion.UnnotifiedMentions(mentioned, notified, author) {
		unnotified = append(unnotified, discussion.MentionKey(key))
	}

	return schema.DiscussionPosted{Message: message, Unnotified: unnotified}, nil
}

func (p *panel) message(ctx context.Context, reader string, discussed *discussionContext, stored storedMessage) (schema.DiscussionMessage, error) {
	isOwn := isAuthor(&stored, reader)
	deleted := stored.deletedAt != nil
	canWrite := !deleted && (isOwn || discussed.canModerate)
	message := schema.DiscussionMessage{ID: stored.id, CreatedAt: discussion.Timestamp(stored.createdAt)}
	if stored.parent != "" {
		message.ParentID = &stored.parent
	}
	if stored.author != nil {
		author, err := p.discussionUser(ctx, stored.author)
		if err != nil {
			return schema.DiscussionMessage{}, err
		}
		message.Author = &author
	}
	if isOwn {
		message.IsOwn = new(true)
	}
	if canWrite {
		message.CanDelete = new(true)
	}
	if stored.answer != nil {
		message.Answer = &schema.DiscussionAnswer{Status: stored.answer.status, Read: stored.answer.read}
		// The browser draws the assistant's Markdown, without its images and its links out of the panel.
		if !deleted && !stored.isUnfinished() {
			message.Body = &stored.body
		}
	} else {
		if !deleted {
			message.BodyHTML = markdown.Message(stored.body)
		}
		if canWrite {
			message.Body, message.CanEdit = &stored.body, new(true)
		}
	}
	if stored.editedAt != nil {
		message.EditedAt = new(discussion.Timestamp(*stored.editedAt))
	}
	if deleted {
		message.Deleted = new(true)
	}

	return message, nil
}

// A discussion never shows a user's email address.
func (p *panel) discussionUser(ctx context.Context, user auth.Authenticatable) (schema.DiscussionUser, error) {
	shown, err := p.panelUser(ctx, user)

	return schema.DiscussionUser{ID: shown.ID, Name: shown.Name, AvatarURL: shown.AvatarURL}, err
}

func (p *panel) notifyDiscussion(ctx context.Context, author auth.Authenticatable, discussed *discussionContext, users []auth.Authenticatable, reason DiscussionReason, body string) error {
	if len(users) == 0 {
		return nil
	}
	shown, err := p.panelUser(ctx, author)
	if err != nil {
		return err
	}

	return p.queueDiscussionNotice(ctx, shown.Name, discussed, users, reason, body)
}

func (p *panel) queueDiscussionNotice(ctx context.Context, author string, discussed *discussionContext, users []auth.Authenticatable, reason DiscussionReason, body string) error {
	toast := NewNotification(p.discussionTitle(ctx, reason, author, discussed.title)).
		Body(discussion.Excerpt(body)).
		Icon(schema.IconMessageCircle).
		Actions(NewNotificationAction(p.trans(ctx, "discussions.notifications.open", nil)).URL(discussed.link)).
		Toast(ctx)
	delivery := discussion.Delivery{Panel: p.id, ContextType: discussed.contextType, ContextKey: discussed.key, Reason: string(reason), Author: author, Notification: toast}
	if discussed.tenant != "" {
		delivery.Tenant = &discussed.tenant
	}
	notifiables := make([]any, len(users))
	for i := range users {
		notifiables[i] = p.users.Value(users[i])
	}

	return notification.Queue[any](ctx, discussion.Notification{Delivery: delivery}, notifiables...)
}

func (p *panel) discussionTitle(ctx context.Context, reason DiscussionReason, author, title string) string {
	key := "discussions.notifications.mentioned"
	if reason == DiscussionReasonReply {
		key = "discussions.notifications.replied"
	}

	return p.trans(ctx, key, map[string]string{"name": author, "title": title})
}

func (p *panel) throttleDiscussion(r *web.Request, user auth.Authenticatable, discussed *discussionContext) error {
	_, err := rate.Attempt(r, "halogen.discussion:"+user.AuthIdentifier()+":"+discussed.contextType, discussionLimit)

	return err
}

func isAuthor(stored *storedMessage, user string) bool {
	return stored.author != nil && stored.author.AuthIdentifier() == user
}

func noStore(response *web.Response) *web.Response {
	return response.WithHeader("Cache-Control", "no-store")
}
