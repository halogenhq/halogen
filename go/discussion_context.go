package halogen

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"net/http"
	"reflect"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/broadcast"
	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/urls"

	"halogenhq.dev/halogen/schema"
)

// discussionPolling is how often an open sheet asks for new messages in a
// panel that the browser isn't connected to, in seconds.
const discussionPolling = 10

// ResourceDiscussions is a resource whose records have discussions: what a
// user may do in the discussion of a record that they may read.
type ResourceDiscussions interface {
	// HasDiscussions reports whether the resource's records have
	// discussions.
	HasDiscussions() bool
	// Discussion returns the discussion of the record that key names, as
	// the user on ctx may reach it, or nil when they may not read it.
	Discussion(ctx context.Context, key DiscussionKey) (*RecordDiscussion, error)
	// ExistingKeys returns the keys among keys, primary keys as text, of
	// the records that still exist, which the prune keeps the messages of.
	ExistingKeys(ctx context.Context, keys []string) ([]string, error)
}

// DiscussionKey names the record of a discussion: by Route, the route key
// that its pages' URLs hold, or by Primary, its primary key as text, which
// the messages' table keys it by.
type DiscussionKey struct {
	Route   string
	Primary string
}

// RecordDiscussion is what a user may do in the discussion of a record that
// they may read.
type RecordDiscussion struct {
	// Key is the record's primary key, as text.
	Key string
	// RouteKey is the record's route key.
	RouteKey string
	// Title is the record's title, which a notification names it by.
	Title string
	// CanView is whether the policy's View lets the user open the record's
	// View page, which a notification links to, rather than its edit page.
	CanView bool
	// CanPost is whether the user may post and reply: the policy's Discuss,
	// or else the read access.
	CanPost bool
	// CanModerate is whether the user may edit or delete the others'
	// messages: the policy's ModerateDiscussion, which nobody has unless set.
	CanModerate bool
}

// Discussions gives each record a discussion on its View and edit pages,
// which the panel's Discussions keeps.
func (r *Resource[M, U]) Discussions() *Resource[M, U] {
	r.discussions = true

	return r
}

// HasDiscussions reports whether the resource's records have discussions.
func (r *Resource[M, U]) HasDiscussions() bool {
	return r.discussions
}

// Discussion returns the discussion of the record that key names, within
// the user's scope, when the policy lets them view or update it.
func (r *Resource[M, U]) Discussion(ctx context.Context, key DiscussionKey) (*RecordDiscussion, error) {
	column, value := r.routeKey, key.Route
	if key.Primary != "" {
		column, value = r.keyColumn, key.Primary
	}
	record, err := r.scoped(ctx).FromRouteBy(routeValue{ctx, value}, "record", column)
	if isPermanent(err) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	canView, err := isAllowed(r.Authorize(ctx, schema.RecordAbilityView, &record))
	if err != nil {
		return nil, err
	}
	if !canView {
		if canUpdate, err := isAllowed(r.Authorize(ctx, schema.RecordAbilityUpdate, &record)); !canUpdate || err != nil {
			return nil, err
		}
	}
	canPost := true
	if r.policy.Discuss != nil {
		if canPost, err = isAllowed(auth.Authorize(ctx, r.policy.Discuss(&record))); err != nil {
			return nil, err
		}
	}
	canModerate := false
	if r.policy.ModerateDiscussion != nil {
		if canModerate, err = isAllowed(auth.Authorize(ctx, r.policy.ModerateDiscussion(&record))); err != nil {
			return nil, err
		}
	}
	primary, err := r.RecordKey(&record)
	if err != nil {
		return nil, err
	}
	routeKey, err := r.RouteKey(&record)
	if err != nil {
		return nil, err
	}
	title, err := r.recordTitle(&record)
	if err != nil {
		return nil, err
	}
	if title == "" {
		title = routeKey
	}

	return &RecordDiscussion{Key: fmt.Sprint(primary), RouteKey: routeKey, Title: title, CanView: canView, CanPost: canPost, CanModerate: canModerate}, nil
}

// ExistingKeys returns the keys among keys of the records that still exist,
// whatever the scope, since the prune runs for no user.
func (r *Resource[M, U]) ExistingKeys(ctx context.Context, keys []string) ([]string, error) {
	field, err := keyFieldType[M]()
	if err != nil {
		return nil, err
	}
	parsed := parsedKeys(field, keys)
	if len(parsed) == 0 {
		return nil, nil
	}
	found, err := model.Query[M]().WhereIn(r.keyColumn, parsed).Pluck[any](ctx, r.keyColumn)
	if err != nil {
		return nil, err
	}
	existing := make([]string, len(found))
	for i, key := range found {
		existing[i] = plainKey(key)
	}

	return existing, nil
}

// hasDiscussions reports whether resource's records have discussions.
func hasDiscussions(resource AnyResource) bool {
	discussed, ok := resource.(ResourceDiscussions)

	return ok && discussed.HasDiscussions()
}

// discussionContext is a discussion that a user may read, and what else
// they may do in it, which every request and every delivery asks again.
type discussionContext struct {
	// contextType is the resource's slug, or the page's.
	contextType string
	// key is the record's primary key, as text, or for a page the current
	// tenant's key, empty without one.
	key string
	// tenant is the segment of the tenant that the discussion is under, in
	// a panel with tenants.
	tenant string
	// title is the record's title, or the page's.
	title string
	// link is the page that the user reaches the discussion on.
	link string
	// url is the discussion's own URL.
	url string
	// channel is the context's private channel, without its private-
	// prefix, empty for a record without a channel of its own.
	channel     string
	canPost     bool
	canModerate bool
}

// ref returns the context as the table keys it in the panel at panel.
func (c *discussionContext) ref(panel string) ContextRef {
	return ContextRef{Panel: panel, ContextType: c.contextType, Key: c.key}
}

// recordDiscussion returns the discussion of resource's record that key
// names, when the panel and the resource have discussions and the user on
// ctx may read it.
func (p *Panel[U]) recordDiscussion(ctx context.Context, resource AnyResource, key DiscussionKey) (*discussionContext, error) {
	discussed, ok := resource.(ResourceDiscussions)
	if p.discussions.store == nil || !ok || !discussed.HasDiscussions() || parentOf(resource) != nil {
		return nil, nil
	}
	record, err := discussed.Discussion(ctx, key)
	if err != nil || record == nil {
		return nil, err
	}
	verb := "edit"
	if record.CanView {
		verb = "show"
	}
	link, err := pageURL(ctx, resource, verb, record.RouteKey)
	if err != nil {
		return nil, err
	}
	slug := resource.Labels().Slug
	discussion, err := panelURL(ctx, slug, "discussion.index", "record", record.RouteKey)
	if err != nil {
		return nil, err
	}
	tenant, _ := tenantOf(ctx)
	channel, _ := recordChannel(p.path, tenant.segment, slug, record.Key)

	return &discussionContext{
		contextType: slug,
		key:         record.Key,
		tenant:      tenant.segment,
		title:       record.Title,
		link:        link,
		url:         discussion,
		channel:     channel,
		canPost:     record.CanPost,
		canModerate: record.CanModerate,
	}, nil
}

// discussedPage is a page of the panel that may have a discussion.
type discussedPage interface {
	pageSlug() string
	pageTitle() string
	allows(ctx context.Context) error
	hasDiscussions() bool
	canModerateDiscussion(ctx context.Context) (bool, error)
}

// pageDiscussion returns the discussion of page keyed key, the key of the
// tenant that it is under or "", when the page has one and the user on ctx
// may open it, which lets them post too.
func (p *Panel[U]) pageDiscussion(ctx context.Context, page discussedPage, key string) (*discussionContext, error) {
	if p.discussions.store == nil || !page.hasDiscussions() {
		return nil, nil
	}
	if allowed, err := isAllowed(page.allows(ctx)); !allowed || err != nil {
		return nil, err
	}
	canModerate, err := page.canModerateDiscussion(ctx)
	if err != nil {
		return nil, err
	}
	tenant, _ := tenantOf(ctx)
	slug := page.pageSlug()
	link := urls.To(ctx, p.under(ctx)+"/"+slug)

	return &discussionContext{
		contextType: slug,
		key:         key,
		tenant:      tenant.segment,
		title:       page.pageTitle(),
		link:        link,
		url:         link + "/discussion",
		channel:     resourceChannel(p.path, tenant.segment, slug),
		canPost:     true,
		canModerate: canModerate,
	}, nil
}

// currentPageDiscussion returns the discussion of page under the request's
// tenant.
func (p *Panel[U]) currentPageDiscussion(ctx context.Context, page discussedPage) (*discussionContext, error) {
	key := ""
	if tenant, ok := tenantOf(ctx); ok {
		key = plainKey(tenant.key)
	}

	return p.pageDiscussion(ctx, page, key)
}

// under returns the panel's path under the tenant of ctx's request.
func (p *Panel[U]) under(ctx context.Context) string {
	base := strings.TrimSuffix(p.path, "/")
	if tenant, ok := tenantOf(ctx); ok {
		return base + "/" + tenant.segment
	}

	return base
}

// storedDiscussion returns the discussion that the table keys as
// contextType and key, as the user on ctx reaches it now: the record's of
// the resource of that slug, or else the page's.
func (p *Panel[U]) storedDiscussion(ctx context.Context, contextType, key string) (*discussionContext, error) {
	for _, resource := range p.resources {
		if parentOf(resource) == nil && resource.Labels().Slug == contextType {
			return p.recordDiscussion(ctx, resource, DiscussionKey{Primary: key})
		}
	}
	for _, page := range p.pages {
		if discussed, ok := page.(discussedPage); ok && page.pageSlug() == contextType {
			return p.pageDiscussion(ctx, discussed, key)
		}
	}

	return nil, nil
}

// reach returns the discussion that the table keys as contextType and key
// under the tenant whose segment is tenant, as user reaches it now: when
// they may open the panel, belong to the tenant in a panel with tenants, and
// may read the discussion. A panel with tenants reaches nobody with a
// discussion under no tenant. ctx carries the panel, and may carry another
// user, whose request asks.
func (p *Panel[U]) reach(ctx context.Context, user *U, contextType, key, tenant string) (*discussionContext, error) {
	ctx = auth.WithUser(ctx, user)
	if allowed, err := isAllowed(auth.Authorize(ctx, p.access)); !allowed || err != nil {
		return nil, err
	}
	if p.tenancy != nil {
		if tenant == "" {
			return nil, nil
		}
		request, err := http.NewRequestWithContext(ctx, http.MethodGet, "/", nil)
		if err != nil {
			return nil, err
		}
		req := builtRequest(request)
		req.SetPathValue("tenant", tenant)
		current, err := p.tenancy.identify(req, user)
		if isPermanent(err) {
			return nil, nil
		}
		if err != nil {
			return nil, err
		}
		ctx = context.WithValue(ctx, tenantKey{}, current)
	}
	found, err := p.storedDiscussion(ctx, contextType, key)
	if isPermanent(err) {
		return nil, nil
	}

	return found, err
}

// mayFollowPageDiscussion reports whether the user may subscribe to the
// channel of the page whose segment of a channel's name is segment: a page
// with a discussion that they may open.
func (p *Panel[U]) mayFollowPageDiscussion(ctx context.Context, segment string) (bool, error) {
	if p.discussions.store == nil {
		return false, nil
	}
	for _, page := range p.pages {
		if discussed, ok := page.(discussedPage); ok && discussed.hasDiscussions() && channelSegment(page.pageSlug()) == segment {
			return isAllowed(page.allows(ctx))
		}
	}

	return false, nil
}

// mayRead reports whether user may read discussion, under its tenant,
// which a mention and a reply ask of each user they would notify.
func (p *Panel[U]) mayRead(ctx context.Context, user *U, discussion *discussionContext) (bool, error) {
	reached, err := p.reach(ctx, user, discussion.contextType, discussion.key, discussion.tenant)

	return reached != nil, err
}

// discussionProp returns the discussion prop of a record's View or edit
// page, which reloads as the user on ctx reads it: none for a user who may
// not read the record's discussion.
func (p *Panel[U]) recordDiscussionProp(ctx context.Context, resource AnyResource, routeKey string) (*inertia.Prop, error) {
	shown, err := p.recordDiscussion(ctx, resource, DiscussionKey{Route: routeKey})
	if err != nil || shown == nil {
		return nil, err
	}
	prop := inertia.Lazy(func(ctx context.Context) (*schema.Discussion, error) {
		current, err := p.recordDiscussion(ctx, resource, DiscussionKey{Route: routeKey})
		if err != nil {
			return nil, err
		}
		return p.discussionOf(ctx, current)
	})

	return p.liveDiscussion(prop, shown), nil
}

// pageDiscussionProp returns the discussion prop of page, which reloads as
// the user on ctx reads it: none for a page without one.
func (p *Panel[U]) pageDiscussionProp(ctx context.Context, page discussedPage) (*inertia.Prop, error) {
	shown, err := p.currentPageDiscussion(ctx, page)
	if err != nil || shown == nil {
		return nil, err
	}
	prop := inertia.Lazy(func(ctx context.Context) (*schema.Discussion, error) {
		current, err := p.currentPageDiscussion(ctx, page)
		if err != nil {
			return nil, err
		}
		return p.discussionOf(ctx, current)
	})

	return p.liveDiscussion(prop, shown), nil
}

// addDiscussionProp adds the discussion prop of a record's page to props,
// for a user who may read the record's discussion.
func (p *Panel[U]) addDiscussionProp(ctx context.Context, resource AnyResource, record any, props inertia.Props) error {
	if p.discussions.store == nil || !hasDiscussions(resource) {
		return nil
	}
	routeKey, err := resource.RouteKey(record)
	if err != nil {
		return err
	}
	prop, err := p.recordDiscussionProp(ctx, resource, routeKey)
	if err != nil || prop == nil {
		return err
	}
	props["discussion"] = prop

	return nil
}

// discussionOf returns the prop of discussion as the button and the sheet
// read it: none once the user may no longer read it.
func (p *Panel[U]) discussionOf(ctx context.Context, discussion *discussionContext) (*schema.Discussion, error) {
	if discussion == nil {
		return nil, nil
	}
	latest, err := p.discussions.store.Latest(ctx, discussion.ref(p.path))
	if err != nil {
		return nil, err
	}
	shown := &schema.Discussion{URL: discussion.url}
	if latest != "" {
		shown.Latest = &latest
	}
	if discussion.canPost {
		shown.CanPost = new(true)
	}
	if !p.broadcasting.isConnected() {
		shown.PollingInterval = new(int64(discussionPolling))
	}

	return shown, nil
}

// liveDiscussion returns prop live on the context's channel in a panel that
// the browser is connected to, where each message's DiscussionChanged
// reloads it.
func (p *Panel[U]) liveDiscussion(prop *inertia.Prop, discussion *discussionContext) *inertia.Prop {
	if discussion.channel == "" || !p.broadcasting.isConnected() {
		return prop
	}

	return prop.LiveOn(broadcast.Private(discussion.channel), DiscussionChanged{})
}

// announceMessage tells the other browsers on the context's channel that
// the message id changed, in a panel that broadcasts. A broadcast that fails
// is reported, and the write, which committed, stands.
func (p *Panel[U]) announceMessage(ctx context.Context, discussion *discussionContext, id string) {
	if !p.broadcasting.enabled || discussion.channel == "" {
		return
	}
	changed := DiscussionChanged{Message: id, channel: discussion.channel}
	if err := broadcast.From(ctx).Event(broadcast.ToOthers(ctx), changed); err != nil {
		laravel.Report(ctx, err)
	}
}

// keyFieldType returns the type of the key field of the model M.
func keyFieldType[M any]() (reflect.Type, error) {
	field, err := model.KeyField(reflect.TypeFor[M]())

	return field.Type, err
}

// parsedKeys returns keys, as text, read as values of the key type t,
// without those that aren't one.
func parsedKeys(t reflect.Type, keys []string) []any {
	var parsed []any
	for _, key := range keys {
		value := reflect.New(t)
		if t.Kind() == reflect.String {
			value.Elem().SetString(key)
		} else if json.Unmarshal([]byte(key), value.Interface()) != nil {
			continue
		}
		parsed = append(parsed, value.Elem().Interface())
	}

	return parsed
}

// plainKey returns a key as text: a string's value, or its number's digits.
func plainKey(key any) string {
	switch key := key.(type) {
	case string:
		return key
	case []byte:
		return string(key)
	}

	return fmt.Sprint(key)
}

// Discussions gives the page a discussion, which the panel's Discussions
// keeps: in a panel with tenants, each tenant has a thread of its own.
// Everyone who may open the page reads it and posts in it.
func (pg *Page[D, U]) Discussions() *Page[D, U] {
	pg.discussions = true

	return pg
}

// ModerateDiscussionFor lets the users whom ability allows edit and delete
// the others' messages in the page's discussion, which nobody does unless
// set.
func (pg *Page[D, U]) ModerateDiscussionFor(ability func() auth.Ability[U]) *Page[D, U] {
	pg.moderators = ability

	return pg
}

func (pg *Page[D, U]) hasDiscussions() bool { return pg.discussions }

// canModerateDiscussion reports whether the user on ctx may edit and
// delete the others' messages in the page's discussion.
func (pg *Page[D, U]) canModerateDiscussion(ctx context.Context) (bool, error) {
	if pg.moderators == nil {
		return false, nil
	}

	return isAllowed(auth.Authorize(ctx, pg.moderators()))
}
