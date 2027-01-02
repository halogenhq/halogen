package halogen

import (
	"context"
	"encoding/base64"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/http"
	"slices"
	"time"

	"github.com/reearth/ygo/crdt"

	laravel "go.laravel.com"
	"go.laravel.com/broadcast"
	"go.laravel.com/date"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/collaboration"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/drafts"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

const (
	collaborationUpdated = "halogen.collaboration"
	// The request to Reverb's HTTP API stays under its 10,000-byte default with the base64 and the envelope.
	maxRelayed            = 6000
	defaultDraftRetention = 30 * 24 * time.Hour
)

// CollaborationDraftStore is the table of the collaborative fields' drafts,
// which package collaboration implements over the application's database:
// one draft per document, which holds the Yjs document's state, every update
// merged into it.
//
// An application may implement one of its own. Halogen adds no method to it:
// what a later release asks of a store is an interface of its own, which a
// store may implement too.
type CollaborationDraftStore interface {
	// Find returns the document's draft, or nil.
	Find(ctx context.Context, document collaboration.Document) (*collaboration.Draft, error)
	// Create stores state as the document's first draft, and reports whether
	// it did: false when the document has one, which another browser stored
	// first.
	Create(ctx context.Context, document collaboration.Document, state []byte) (bool, error)
	// Replace replaces the state of the document's draft whose version is
	// version with state, as the next version, and reports whether it did:
	// false when another write changed the draft since it was read, or it is
	// gone.
	Replace(ctx context.Context, document collaboration.Document, version int64, state []byte) (bool, error)
	// Prune deletes the drafts of the panel at panel that no edit changed
	// since before, and returns how many it deleted.
	Prune(ctx context.Context, panel string, before time.Time) (int64, error)
	// HasTable reports whether the database has the store's table.
	HasTable(ctx context.Context) (bool, error)
}

type panelCollaboration struct {
	drafts    CollaborationDraftStore
	retention time.Duration
}

// CollaborationDrafts keeps the drafts of the collaborative rich editors of
// the panel's forms in drafts, the value of package collaboration:
//
//	panel.CollaborationDrafts(collaboration.New("halogen_collaboration_drafts"))
//
// A collaborative field is one Yjs document per record, which the users who
// may edit the record write together, each seeing the others' carets. The
// document syncs as a draft that never touches the record: the server
// merges each update into the draft, relays it to the other browsers on the
// document's channel, and the draft reaches the record only through a save.
// The prune deletes a draft left idle for 30 days, unless
// CollaborationDraftRetention says otherwise.
func (p *Panel[U]) CollaborationDrafts(drafts CollaborationDraftStore) *Panel[U] {
	p.engine.checks.sets("CollaborationDrafts")
	p.engine.collaboration.drafts = storeOrNone(drafts)

	return p
}

// CollaborationDraftRetention sets how long a draft stays without an edit
// before the prune deletes it, 30 days unless set.
func (p *Panel[U]) CollaborationDraftRetention(retention time.Duration) *Panel[U] {
	p.engine.checks.sets("CollaborationDraftRetention")
	if retention <= 0 {
		p.engine.checks.problem(errors.New("CollaborationDraftRetention takes a duration above zero, such as 7*24*time.Hour"))
	}
	p.engine.collaboration.retention = retention

	return p
}

func (p *panel) collaborationProblems(booted map[*resource]bool) []error {
	var lacks []string
	if p.collaboration.drafts == nil {
		lacks = append(lacks, "and the panel keeps no drafts: add CollaborationDrafts to the panel")
	}
	if !p.withoutUI && !p.broadcasting.enabled {
		lacks = append(lacks, "which its editors share over a broadcast: add Broadcasting to the panel")
	}
	var problems []error
	for _, resource := range p.resources {
		if !booted[resource] {
			continue
		}
		for _, field := range resource.collaborativeFields() {
			for _, lack := range lacks {
				problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource's %s editor is collaborative, %s", p.id, resource.Labels().Slug, field, lack))
			}
		}
	}

	return problems
}

func (p *panel) pruneDrafts(ctx context.Context) error {
	if p.collaboration.drafts == nil {
		return nil
	}
	retention := p.collaboration.retention
	if retention <= 0 {
		retention = defaultDraftRetention
	}
	_, err := p.collaboration.drafts.Prune(ctx, p.rowsPath(), date.Now(ctx).UTC().Add(-retention))

	return err
}

func (r *resource) collaborativeFields() []string {
	var fields []string
	for _, input := range r.resolved.inputs {
		if isCollaborative(input) {
			fields = append(fields, input.Field.Column)
		}
	}

	return fields
}

func isCollaborative(input bind.Input) bool {
	return input.Content != nil && input.Content.Collaborative
}

// The user may join when they could write the field now: the policy, the form's lock and the field's conditions allow it.
func (r *resource) joinDocument(ctx context.Context, routeKey, field string) (string, error) {
	if !slices.Contains(r.collaborativeFields(), field) {
		return "", web.Errorf(http.StatusNotFound, "Not Found")
	}
	forbidden := web.Errorf(http.StatusForbidden, "Forbidden")
	// The create page may write the column through a field of its own.
	at := slices.IndexFunc(r.resolved.inputs, func(input bind.Input) bool {
		return input.Field.Column == field && isCollaborative(input) && input.Writes(schema.OperationEdit)
	})
	if at < 0 {
		return "", forbidden
	}
	input := r.resolved.inputs[at]
	record, err := r.find(ctx, routeKey)
	if err != nil {
		return "", err
	}
	if err := r.authorize(ctx, schema.RecordAbilityUpdate, record); err != nil {
		return "", err
	}
	if locked, err := r.lockedForm(ctx, record); err != nil || locked != nil {
		return "", cmpError(err, forbidden)
	}
	access, err := r.fieldAccess(ctx)
	if err != nil {
		return "", err
	}
	if access.IsHidden(field) || access.IsLocked(field) {
		return "", forbidden
	}
	attributes, err := r.attributes(ctx, pageReader, record)
	if err != nil {
		return "", err
	}
	values := make(map[string]any, len(attributes))
	for column, value := range attributes {
		var decoded any
		if err := json.Unmarshal(value, &decoded); err != nil {
			return "", err
		}
		values[column] = decoded
	}
	values = bind.InLocale(r.resolved.inputs, values, bind.FirstContentLocale(ctx))
	states, _, settled := bind.ResolveStates(r.resolved.inputs, values, schema.OperationEdit, access)
	conditions := input.Conditions
	hidden := conditions.VisibleWhen != nil && !conditions.VisibleWhen.Evaluate(values) || conditions.HiddenWhen != nil && conditions.HiddenWhen.Evaluate(values)
	if !settled || states.IsExcluded(field) || hidden {
		return "", forbidden
	}
	key, err := r.recordKeyOf(record)

	return fmt.Sprint(key), err
}

func cmpError(err, fallback error) error {
	if err != nil {
		return err
	}

	return fallback
}

func (p *panel) joinDocument(ctx context.Context, resource *resource, routeKey, field string) (collaboration.Document, error) {
	if p.collaboration.drafts == nil {
		return collaboration.Document{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	key, err := resource.joinDocument(ctx, routeKey, field)

	return collaboration.Document{Panel: p.rowsPath(), Resource: resource.Labels().Slug, Key: key, Field: field}, err
}

func (p *panel) collaborationRoutes(route *routing.Router, pages *resourcePages) {
	if p.collaboration.drafts == nil || len(pages.resource.collaborativeFields()) == 0 {
		return
	}
	in := func(handle func(*web.Request, collaboration.Document) *web.Response) web.Handler {
		return func(r *web.Request) *web.Response {
			bound, err := pages.resolve(r)
			if err != nil {
				return web.Fail(err)
			}
			document, err := p.joinDocument(r, bound.resource, r.PathValue("record"), r.PathValue("field"))
			if err != nil {
				return web.Fail(err)
			}
			return handle(r, document)
		}
	}
	route = reading(route)
	route.Get("/{record}/fields/{field}/collaboration", in(p.showDraft)).Name("fields.collaboration.show")
	route.Post("/{record}/fields/{field}/collaboration", in(p.syncDraft)).Name("fields.collaboration.update")
}

func (p *panel) showDraft(r *web.Request, document collaboration.Document) *web.Response {
	draft, err := drafts.Find(r, p.collaboration.drafts, document)
	if err != nil {
		return web.Fail(err)
	}
	if draft == nil {
		return web.JSON(schema.CollaborationSync{})
	}
	update := draft.State
	if query := r.URL.Query(); query.Has("state_vector") {
		encoded, err := base64.StdEncoding.DecodeString(query.Get("state_vector"))
		if err != nil {
			return web.Fail(drafts.InvalidUpdate())
		}
		vector, err := crdt.DecodeStateVectorV1(encoded)
		if err != nil {
			return web.Fail(drafts.InvalidUpdate())
		}
		if update, err = crdt.DiffUpdateV1(draft.State, vector); err != nil {
			return web.Fail(drafts.InvalidUpdate())
		}
	}

	return web.JSON(schema.CollaborationSync{Update: new(base64.StdEncoding.EncodeToString(update))})
}

func (p *panel) syncDraft(r *web.Request, document collaboration.Document) *web.Response {
	sent, err := r.JSON[schema.CollaborationUpdate]()
	if err != nil {
		return web.Fail(drafts.InvalidUpdate())
	}
	update, err := base64.StdEncoding.DecodeString(sent.Update)
	if err != nil {
		return web.Fail(drafts.InvalidUpdate())
	}
	if _, err := crdt.EncodeStateVectorFromUpdate(update); err != nil || !drafts.IsBounded(update) {
		return web.Fail(drafts.InvalidUpdate())
	}
	var accepted bool
	if sent.Initial != nil && *sent.Initial {
		accepted, err = p.collaboration.drafts.Create(r, document, update)
	} else {
		accepted, err = drafts.Merge(r, p.collaboration.drafts, document, update)
	}
	if err != nil {
		return web.Fail(err)
	}
	if accepted && p.broadcasting.isConnected() {
		p.relay(broadcast.ToOthers(r), document, update)
	}

	return web.JSON(schema.CollaborationAccepted{Accepted: accepted})
}

// A relay that fails is reported, and the browsers catch up as they next sync.
func (p *panel) relay(ctx context.Context, document collaboration.Document, update []byte) {
	relayed := schema.CollaborationUpdated{}
	if len(update) <= maxRelayed {
		relayed.Update = new(base64.StdEncoding.EncodeToString(update))
	}
	tenant, _ := tenantOf(ctx)
	channel := broadcast.Private(collaborationChannel(p.channelPath(), tenant.Segment, document.Resource, document.Key, document.Field))
	if err := broadcast.From(ctx).SendNow(ctx, channel, collaborationUpdated, relayed); err != nil {
		laravel.Report(ctx, err)
	}
}

func collaborationChannel(path, tenant, slug, key, field string) string {
	return "halogen-collaboration." + panelSegment(path, tenant) + "." + channelSegment(slug) + "." + key + "." + field
}

// A nested resource's channel names its path under the parent record, which the user must be able to view.
func (p *panel) mayJoinChannel(r *web.Request) (bool, error) {
	if !isCurrentTenant(r) {
		return false, nil
	}
	resource, err := p.channelResource(r, r.PathValue("resource"))
	if resource == nil || isPermanent(err) {
		return false, nil
	}
	if err != nil {
		return false, err
	}
	record, err := resource.findByKey(r, r.PathValue("key"))
	if isPermanent(err) {
		return false, nil
	}
	if err != nil {
		return false, err
	}
	routeKey, err := resource.routeKeyOf(record)
	if err != nil {
		return false, err
	}
	document, err := p.joinDocument(r, resource, routeKey, r.PathValue("field"))
	if isPermanent(err) {
		return false, nil
	}

	return err == nil && document.Key == r.PathValue("key"), err
}

func (p *panel) uploadDocument(r *web.Request, sent uploadRequest, field bind.Input) (string, error) {
	if _, onPage := sent.Page.Get(); !isCollaborative(field) || onPage || sent.Record == "" || sent.Action != "" {
		return "", nil
	}
	resource := p.resourceBySlug(sent.Resource)
	if resource == nil {
		return "", nil
	}
	document, err := p.joinDocument(r, resource, sent.Record, sent.Field)

	return document.Key, err
}

// Swaps spent upload tokens for stored paths in each open editor; on failure the uploads stay for the next save.
func (p *panel) settleAttachments(ctx context.Context, slug string, attached *upload.Attached) {
	for document, update := range drafts.Settle(ctx, p.collaboration.drafts, p.rowsPath(), slug, attached) {
		if p.broadcasting.isConnected() {
			p.relay(ctx, document, update)
		}
	}
}
