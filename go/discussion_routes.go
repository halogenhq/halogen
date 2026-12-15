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
}

// childRoutes registers the post and the mention picker, which share the shape of a record's other routes.
func (p *Panel[U]) discussionRoutes(route *routing.Router, pages *resourcePages[U]) {
	if !p.hasRecordDiscussions(pages.resource) {
		return
	}
	in := func(handle func(*web.Request, func() (*discussionContext, error)) *web.Response) web.Handler {
		return func(r *web.Request) *web.Response {
			return handle(r, func() (*discussionContext, error) { return p.recordContext(r, pages.resource) })
		}
	}
	route = reading(route)
	route.Get("/{record}/"+discussionSegment, in(p.thread)).Name("discussion.index")
	route.Patch("/{record}/"+discussionSegment+"/{message}", in(p.editMessage)).Name("discussion.update")
	route.Delete("/{record}/"+discussionSegment+"/{message}", in(p.deleteMessage)).Name("discussion.destroy")
}

// A record's discussion shares its post and its mention picker with the routes of the nested resources' pages, and
// writes nothing to the session.
func isDiscussion(r *web.Request) bool {
	return r.PathValue("child") == discussionSegment || r.PathValue("downloads") == discussionSegment
}

func (p *Panel[U]) hasRecordDiscussions(resource anyResource) bool {
	return p.discussions.store != nil && resource.hasDiscussions() && !resource.isNested()
}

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

func (p *Panel[U]) recordContext(r *web.Request, resource anyResource) (*discussionContext, error) {
	discussed, err := p.recordDiscussion(r, resource, DiscussionKey{Route: r.PathValue("record")})
	if err == nil && discussed == nil {
		err = web.Errorf(http.StatusNotFound, "Not Found")
	}

	return discussed, err
}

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
	route = reading(route)
	path, name := "/"+page.pageSlug()+"/"+discussionSegment, dotted(page.pageSlug())+".discussion."
	route.Get(path, in(p.thread)).Name(name + "index")
	route.Post(path, in(p.postMessage)).Name(name + "store")
	route.Get(path+"/mentions", in(p.mentionCandidates)).Name(name + "mentions")
	route.Patch(path+"/{message}", in(p.editMessage)).Name(name + "update")
	route.Delete(path+"/{message}", in(p.deleteMessage)).Name(name + "destroy")
}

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

// A reply to a reply joins its thread, which stays one level deep.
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

// Only a mention that the edit adds notifies, so that fixing a typo notifies nobody twice.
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

// A discussion never shows a user's email address.
func (p *Panel[U]) discussionUser(user *U) (schema.DiscussionUser, error) {
	shown, err := p.panelUser(user)

	return schema.DiscussionUser{ID: shown.ID, Name: shown.Name, AvatarURL: shown.AvatarURL}, err
}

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

func (p *Panel[U]) throttleDiscussion(r *web.Request, user *U, discussed *discussionContext) error {
	_, err := rate.Attempt(r, "halogen.discussion:"+(*user).AuthIdentifier()+":"+discussed.contextType, discussionLimit)

	return err
}

func isAuthor[U auth.Authenticatable](stored *discussions.StoredMessage[U], user string) bool {
	return stored.Author != nil && (*stored.Author).AuthIdentifier() == user
}

func noStore(response *web.Response) *web.Response {
	return response.WithHeader("Cache-Control", "no-store")
}
