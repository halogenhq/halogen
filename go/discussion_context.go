package halogen

import (
	"context"
	"fmt"
	"reflect"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/broadcast"
	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/discussions"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/tenant"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// In seconds, in a panel that the browser isn't connected to.
const discussionPolling = 10

// discussionKey names the record of a discussion: by Route, the route key
// that its pages' URLs hold, or by Primary, its primary key as text, which
// the messages' table keys it by.
type discussionKey struct {
	Route   string
	Primary string
}

// discussedRecord is what a user may do in the discussion of a record that
// they may read.
type discussedRecord struct {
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
	// record is a pointer to the record.
	record any
}

// Discussions gives each record a discussion on its View and edit pages,
// which the panel's Discussions keeps.
func (r *Resource[M, U]) Discussions() *Resource[M, U] {
	r.engine.discussions = true

	return r
}

func (r *resource) hasDiscussions() bool {
	return r.discussions
}

func (r *resource) discussion(ctx context.Context, key discussionKey) (*discussedRecord, error) {
	column, value := r.resolved.routeKey, key.Route
	if key.Primary != "" {
		column, value = r.resolved.keyColumn, key.Primary
	}
	record, err := r.scoped(ctx).FromRouteBy(ctx, value, column)
	if isPermanent(err) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}

	return r.discussionOn(ctx, record, func(ability schema.RecordAbility) error { return r.authorize(ctx, ability, record) })
}

// A page that has read the record passes what the policy said of it as may.
func (r *resource) discussionOn(ctx context.Context, record any, may func(schema.RecordAbility) error) (*discussedRecord, error) {
	canView, err := isAllowed(may(schema.RecordAbilityView))
	if err != nil {
		return nil, err
	}
	// The thread shows on the View page and the edit page, so a reader who can open neither has none.
	canView = canView && !r.pages.withoutView
	if !canView {
		if !r.hasEditPage() {
			return nil, nil
		}
		if canUpdate, err := isAllowed(may(schema.RecordAbilityUpdate)); !canUpdate || err != nil {
			return nil, err
		}
	}
	canPost := true
	if r.policy.discuss != nil {
		if canPost, err = isAllowed(r.asks(ctx, "discuss", r.policy.discuss, record)); err != nil {
			return nil, err
		}
	}
	canModerate := false
	if r.policy.moderateDiscussion != nil {
		if canModerate, err = isAllowed(r.asks(ctx, "moderate_discussion", r.policy.moderateDiscussion, record)); err != nil {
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
	title, err := r.recordTitle(ctx, record)
	if err != nil {
		return nil, err
	}
	if title == "" {
		title = routeKey
	}

	return &discussedRecord{Key: fmt.Sprint(primary), RouteKey: routeKey, Title: title, CanView: canView, CanPost: canPost, CanModerate: canModerate, record: record}, nil
}

// The prune runs for no user, so no scope narrows the keys.
func (r *resource) existingKeys(ctx context.Context, keys []string) ([]string, error) {
	field, err := keyFieldType(r.model.Type())
	if err != nil {
		return nil, err
	}
	parsed := bind.ParsedKeys(keys, field)
	if len(parsed) == 0 {
		return nil, nil
	}
	found, err := r.model.Query().WhereIn(r.resolved.keyColumn, parsed).Pluck(ctx, r.resolved.keyColumn)
	if err != nil {
		return nil, err
	}
	existing := make([]string, len(found))
	for i, key := range found {
		existing[i] = tenant.KeyText(key)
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
	// Nil for a page's.
	resource *resource
	record   any
}

// The labels of the fields that the assistant reads here, or nil where it takes no question.
func (c *discussionContext) reads(ctx context.Context, p *panel) []string {
	if c.resource == nil {
		return nil
	}

	return c.resource.discussionReads(ctx, p)
}

func (c *discussionContext) ref(panel string) discussions.ContextRef {
	return discussions.ContextRef{Panel: panel, ContextType: c.contextType, Key: c.key}
}

func (p *panel) discusses(resource *resource) bool {
	return p.discussions.store != nil && resource.hasDiscussions() && !resource.isNested()
}

func (p *panel) recordDiscussion(ctx context.Context, resource *resource, key discussionKey) (*discussionContext, error) {
	if !p.discusses(resource) {
		return nil, nil
	}
	record, err := resource.discussion(ctx, key)
	if err != nil || record == nil {
		return nil, err
	}

	return p.recordContext(ctx, resource, record)
}

func (p *panel) recordContext(ctx context.Context, resource *resource, record *discussedRecord) (*discussionContext, error) {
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
		resource:    resource,
		record:      record.record,
	}, nil
}

func (p *panel) pageDiscussion(ctx context.Context, page *schemaPage, key string) (*discussionContext, error) {
	if p.discussions.store == nil || !page.discussions {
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
	slug := page.path()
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

func (p *panel) currentPageDiscussion(ctx context.Context, page *schemaPage) (*discussionContext, error) {
	return p.pageDiscussion(ctx, page, discussionTenant(ctx))
}

func discussionTenant(ctx context.Context) string {
	if current, ok := tenantOf(ctx); ok {
		return tenant.KeyText(current.Key)
	}

	return ""
}

func (p *panel) storedDiscussion(ctx context.Context, contextType, key string) (*discussionContext, error) {
	for _, resource := range p.resources {
		if !resource.isNested() && resource.Labels().Slug == contextType {
			return p.recordDiscussion(ctx, resource, discussionKey{Primary: key})
		}
	}
	for _, page := range p.pages {
		if page.path() == contextType {
			return p.pageDiscussion(ctx, page, key)
		}
	}

	return nil, nil
}

func (p *panel) reach(ctx context.Context, user auth.Authenticatable, contextType, key, tenant string) (*discussionContext, error) {
	_, found, err := p.enterDiscussion(ctx, user, contextType, key, tenant)

	return found, err
}

// ctx may carry another user, whose request asks; a panel with tenants reaches nobody without a tenant. The context
// that it returns has the user and their tenant.
func (p *panel) enterDiscussion(ctx context.Context, user auth.Authenticatable, contextType, key, tenant string) (context.Context, *discussionContext, error) {
	ctx = p.users.With(ctx, user)
	if allowed, err := p.access.Allows(ctx); !allowed || err != nil {
		return ctx, nil, err
	}
	if p.tenancy != nil {
		if tenant == "" {
			return ctx, nil, nil
		}
		current, member, err := p.tenancy.membership(ctx, user, tenant)
		if !member || err != nil {
			return ctx, nil, err
		}
		ctx = p.withTenant(ctx, current)
	}
	found, err := p.storedDiscussion(ctx, contextType, key)
	if isPermanent(err) {
		return ctx, nil, nil
	}

	return ctx, found, err
}

func (p *panel) mayFollowPageDiscussion(ctx context.Context, segment string) (bool, error) {
	if p.discussions.store == nil {
		return false, nil
	}
	for _, page := range p.pages {
		if page.discussions && channelSegment(page.path()) == segment {
			return isAllowed(page.allows(ctx))
		}
	}

	return false, nil
}

func (p *panel) mayRead(ctx context.Context, user auth.Authenticatable, discussion *discussionContext) (bool, error) {
	reached, err := p.reach(ctx, user, discussion.contextType, discussion.key, discussion.tenant)

	return reached != nil, err
}

func (pg *resourcePages) discussionProp(r *web.Request, record any) (*inertia.Prop, error) {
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

func (p *panel) pageDiscussionProp(ctx context.Context, page *schemaPage) (*inertia.Prop, error) {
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

func (p *panel) discussionOf(ctx context.Context, discussion *discussionContext) (*schema.Discussion, error) {
	if discussion == nil {
		return nil, nil
	}
	latest, err := p.discussions.store.Latest(ctx, discussion.ref(p.rowsPath()))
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

func (p *panel) liveDiscussion(prop *inertia.Prop, discussion *discussionContext) *inertia.Prop {
	if discussion.channel == "" || !p.broadcasting.isConnected() {
		return prop
	}

	return prop.LiveOn(broadcast.Private(discussion.channel), DiscussionChanged{})
}

// A broadcast that fails is reported, and the write, which committed, stands.
func (p *panel) announceMessage(ctx context.Context, discussion *discussionContext, id string) {
	p.announceOn(broadcast.ToOthers(ctx), discussion.channel, id)
}

func (p *panel) announceOn(ctx context.Context, channel, id string) {
	if !p.broadcasting.enabled || channel == "" {
		return
	}
	if err := broadcast.From(ctx).Event(ctx, DiscussionChanged{Message: id, channel: channel}); err != nil {
		laravel.Report(ctx, err)
	}
}

func keyFieldType(of reflect.Type) (reflect.Type, error) {
	field, err := model.KeyField(of)

	return field.Type, err
}

// Discussions gives the page a discussion, which the panel's Discussions
// keeps: in a panel with tenants, each tenant has a thread of its own.
// Everyone who may open the page reads it and posts in it.
func (pg *Page[D, U]) Discussions() *Page[D, U] {
	pg.engine.discussions = true

	return pg
}

// ModerateDiscussionFor lets the users whom ability allows edit and delete
// the others' messages in the page's discussion, which nobody does unless
// set.
func (pg *Page[D, U]) ModerateDiscussionFor[A ~func() auth.Ability[U]](ability A) *Page[D, U] {
	pg.engine.moderators = users.NamedOf(ability)

	return pg
}

func (pg *schemaPage) canModerateDiscussion(ctx context.Context) (bool, error) {
	if pg.moderators == nil {
		return false, nil
	}

	return pg.moderators.Allows(ctx)
}
