package halogen

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"reflect"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/broadcast"
	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/discussions"
	"halogenhq.dev/halogen/schema"
)

// In seconds, in a panel that the browser isn't connected to.
const discussionPolling = 10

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

func (r *Resource[M, U]) hasDiscussions() bool {
	return r.discussions
}

func (r *Resource[M, U]) discussion(ctx context.Context, key DiscussionKey) (*RecordDiscussion, error) {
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

	return r.discussionOn(ctx, &record, func(ability schema.RecordAbility) error { return r.authorize(ctx, ability, &record) })
}

// A page that has read the record passes what the policy said of it as may.
func (r *Resource[M, U]) discussionOn(ctx context.Context, record any, may func(schema.RecordAbility) error) (*RecordDiscussion, error) {
	canView, err := isAllowed(may(schema.RecordAbilityView))
	if err != nil {
		return nil, err
	}
	if !canView {
		if canUpdate, err := isAllowed(may(schema.RecordAbilityUpdate)); !canUpdate || err != nil {
			return nil, err
		}
	}
	canPost := true
	if r.policy.Discuss != nil {
		if canPost, err = isAllowed(auth.Authorize(ctx, r.policy.Discuss(record.(*M)))); err != nil {
			return nil, err
		}
	}
	canModerate := false
	if r.policy.ModerateDiscussion != nil {
		if canModerate, err = isAllowed(auth.Authorize(ctx, r.policy.ModerateDiscussion(record.(*M)))); err != nil {
			return nil, err
		}
	}
	primary, err := r.recordKeyOf(record)
	if err != nil {
		return nil, err
	}
	routeKey, err := r.routeKeyOf(record)
	if err != nil {
		return nil, err
	}
	title, err := r.recordTitle(record)
	if err != nil {
		return nil, err
	}
	if title == "" {
		title = routeKey
	}

	return &RecordDiscussion{Key: fmt.Sprint(primary), RouteKey: routeKey, Title: title, CanView: canView, CanPost: canPost, CanModerate: canModerate}, nil
}

// The prune runs for no user, so no scope narrows the keys.
func (r *Resource[M, U]) existingKeys(ctx context.Context, keys []string) ([]string, error) {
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

// Every request and every delivery builds it again, since access may have changed.
type discussionContext struct {
	// The resource's slug, or the page's.
	contextType string
	// The record's primary key as text, or the tenant's for a page.
	key    string
	tenant string
	title  string
	link   string
	url    string
	// Without its private- prefix, and empty for a record without a channel of its own.
	channel     string
	canPost     bool
	canModerate bool
}

func (c *discussionContext) ref(panel string) discussions.ContextRef {
	return discussions.ContextRef{Panel: panel, ContextType: c.contextType, Key: c.key}
}

func (p *Panel[U]) discusses(resource anyResource) bool {
	return p.discussions.store != nil && resource.hasDiscussions() && !resource.isNested()
}

func (p *Panel[U]) recordDiscussion(ctx context.Context, resource anyResource, key DiscussionKey) (*discussionContext, error) {
	if !p.discusses(resource) {
		return nil, nil
	}
	record, err := resource.discussion(ctx, key)
	if err != nil || record == nil {
		return nil, err
	}

	return p.recordContext(ctx, resource, record)
}

func (p *Panel[U]) recordContext(ctx context.Context, resource anyResource, record *RecordDiscussion) (*discussionContext, error) {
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
	channel, _ := recordChannel(p.channelPath(), tenant.Segment, slug, record.Key)

	return &discussionContext{
		contextType: slug,
		key:         record.Key,
		tenant:      discussionTenant(ctx),
		title:       record.Title,
		link:        link,
		url:         discussion,
		channel:     channel,
		canPost:     record.CanPost,
		canModerate: record.CanModerate,
	}, nil
}

type discussedPage interface {
	pageSlug() string
	pageTitle(ctx context.Context) string
	allows(ctx context.Context) error
	hasDiscussions() bool
	canModerateDiscussion(ctx context.Context) (bool, error)
}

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
	link, err := panelURL(ctx, slug, "show")
	if err != nil {
		return nil, err
	}

	return &discussionContext{
		contextType: slug,
		key:         key,
		tenant:      discussionTenant(ctx),
		title:       page.pageTitle(ctx),
		link:        link,
		url:         link + "/discussion",
		channel:     resourceChannel(p.channelPath(), tenant.Segment, slug),
		canPost:     true,
		canModerate: canModerate,
	}, nil
}

func (p *Panel[U]) currentPageDiscussion(ctx context.Context, page discussedPage) (*discussionContext, error) {
	return p.pageDiscussion(ctx, page, discussionTenant(ctx))
}

func discussionTenant(ctx context.Context) string {
	if tenant, ok := tenantOf(ctx); ok {
		return plainKey(tenant.Key)
	}

	return ""
}

func (p *Panel[U]) storedDiscussion(ctx context.Context, contextType, key string) (*discussionContext, error) {
	for _, resource := range p.resources {
		if !resource.isNested() && resource.Labels().Slug == contextType {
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

// ctx may carry another user, whose request asks; a panel with tenants reaches nobody without a tenant.
func (p *Panel[U]) reach(ctx context.Context, user *U, contextType, key, tenant string) (*discussionContext, error) {
	ctx = auth.WithUser(ctx, user)
	if allowed, err := isAllowed(auth.Authorize(ctx, p.access())); !allowed || err != nil {
		return nil, err
	}
	if p.tenancy != nil {
		if tenant == "" {
			return nil, nil
		}
		current, member, err := p.tenancy.membership(ctx, user, tenant)
		if !member || err != nil {
			return nil, err
		}
		ctx = p.withTenant(ctx, current)
	}
	found, err := p.storedDiscussion(ctx, contextType, key)
	if isPermanent(err) {
		return nil, nil
	}

	return found, err
}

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

func (p *Panel[U]) mayRead(ctx context.Context, user *U, discussion *discussionContext) (bool, error) {
	reached, err := p.reach(ctx, user, discussion.contextType, discussion.key, discussion.tenant)

	return reached != nil, err
}

func (pg *resourcePages[U]) discussionProp(r *web.Request, record any) (*inertia.Prop, error) {
	p := pg.panel
	if !p.discusses(pg.resource) {
		return nil, nil
	}
	discussion, err := pg.resource.discussionOn(r, record, func(ability schema.RecordAbility) error {
		return pg.authorize(r, ability, record)
	})
	if err != nil || discussion == nil {
		return nil, err
	}
	shown, err := p.recordContext(r, pg.resource, discussion)
	if err != nil {
		return nil, err
	}
	prop := inertia.Lazy(func(ctx context.Context) (*schema.Discussion, error) { return p.discussionOf(ctx, shown) })

	return p.liveDiscussion(prop, shown), nil
}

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

func (p *Panel[U]) liveDiscussion(prop *inertia.Prop, discussion *discussionContext) *inertia.Prop {
	if discussion.channel == "" || !p.broadcasting.isConnected() {
		return prop
	}

	return prop.LiveOn(broadcast.Private(discussion.channel), DiscussionChanged{})
}

// A broadcast that fails is reported, and the write, which committed, stands.
func (p *Panel[U]) announceMessage(ctx context.Context, discussion *discussionContext, id string) {
	if !p.broadcasting.enabled || discussion.channel == "" {
		return
	}
	changed := DiscussionChanged{Message: id, channel: discussion.channel}
	if err := broadcast.From(ctx).Event(broadcast.ToOthers(ctx), changed); err != nil {
		laravel.Report(ctx, err)
	}
}

func keyFieldType[M any]() (reflect.Type, error) {
	field, err := model.KeyField(reflect.TypeFor[M]())

	return field.Type, err
}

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

func (pg *Page[D, U]) canModerateDiscussion(ctx context.Context) (bool, error) {
	if pg.moderators == nil {
		return false, nil
	}

	return isAllowed(auth.Authorize(ctx, pg.moderators()))
}
