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

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/schema"
)

const (
	// collaborationUpdated is the message that relays an update on a
	// document's channel.
	collaborationUpdated = "halogen.collaboration"
	// maxRelayed is the largest update that a broadcast relays, whose
	// request to Reverb's HTTP API stays under its 10,000-byte default with
	// the base64 and the envelope. A bigger one is relayed without its bytes,
	// and each browser fetches it.
	maxRelayed = 6000
	// mergeAttempts is how many times an update is merged again into a
	// draft that another update changed meanwhile.
	mergeAttempts = 5
	// collaborationFragment is the fragment of the Yjs document that the
	// editor binds, as TipTap's Collaboration names it.
	collaborationFragment = "default"
	// defaultDraftRetention is how long a draft stays without an edit before
	// the prune deletes it, unless CollaborationDraftRetention sets it.
	defaultDraftRetention = 30 * 24 * time.Hour
)

// CollaborationDraftStore is the table of the collaborative fields' drafts,
// which package collaboration implements over the application's database:
// one draft per document, which holds the Yjs document's state, every update
// merged into it.
type CollaborationDraftStore interface {
	// Find returns the document's draft, or nil.
	Find(ctx context.Context, document Document) (*Draft, error)
	// Create stores state as the document's first draft, and reports whether
	// it did: false when the document has one, which another browser stored
	// first.
	Create(ctx context.Context, document Document, state []byte) (bool, error)
	// Replace replaces the state of the document's draft whose version is
	// version with state, as the next version, and reports whether it did:
	// false when another write changed the draft since it was read, or it is
	// gone.
	Replace(ctx context.Context, document Document, version int64, state []byte) (bool, error)
	// Prune deletes the drafts of the panel at panel that no edit changed
	// since before, and returns how many it deleted.
	Prune(ctx context.Context, panel string, before time.Time) (int64, error)
	// HasTable reports whether the database has the store's table.
	HasTable(ctx context.Context) (bool, error)
}

// Document is one collaborative document: the field Field of the record
// whose primary key is Key, as text, which stays the same when a save
// changes its route key, of the resource Resource, its slug, of the panel at
// Panel.
type Document struct {
	Panel    string
	Resource string
	Key      string
	Field    string
}

// Draft is a document's stored draft: the Yjs document's state, as one
// update in Yjs's first encoding, and how many times it changed, which a
// replace checks so that no update is lost.
type Draft struct {
	State   []byte
	Version int64
}

// panelCollaboration is the panel's collaborative drafts: their store, and
// how long one stays without an edit.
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
	p.checks.sets("CollaborationDrafts")
	p.collaboration.drafts = drafts

	return p
}

// CollaborationDraftRetention sets how long a draft stays without an edit
// before the prune deletes it, 30 days unless set.
func (p *Panel[U]) CollaborationDraftRetention(retention time.Duration) *Panel[U] {
	p.checks.sets("CollaborationDraftRetention")
	if p.collaboration.drafts == nil || retention <= 0 {
		p.checks.problem(errors.New("CollaborationDraftRetention needs CollaborationDrafts and a positive duration"))
	}
	p.collaboration.retention = retention

	return p
}

// collaborationProblems returns the resources of the panel with a
// collaborative field in a panel without drafts.
func (p *Panel[U]) collaborationProblems(booted map[AnyResource]bool) []error {
	if p.collaboration.drafts != nil {
		return nil
	}
	var problems []error
	for _, resource := range p.resources {
		collaborative, ok := resource.(interface{ collaborativeFields() []string })
		if !ok || !booted[resource] {
			continue
		}
		for _, field := range collaborative.collaborativeFields() {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource's %s editor is collaborative, and the panel keeps no drafts: add CollaborationDrafts to the panel", p.id, resource.Labels().Slug, field))
		}
	}

	return problems
}

// pruneDrafts deletes the drafts that no edit changed within the panel's
// retention.
func (p *Panel[U]) pruneDrafts(ctx context.Context) error {
	if p.collaboration.drafts == nil {
		return nil
	}
	retention := p.collaboration.retention
	if retention <= 0 {
		retention = defaultDraftRetention
	}
	_, err := p.collaboration.drafts.Prune(ctx, p.path, date.Now(ctx).UTC().Add(-retention))

	return err
}

// collaborativeFields returns the columns of the form's collaborative
// editors.
func (r *Resource[M, U]) collaborativeFields() []string {
	var fields []string
	for _, input := range r.inputs {
		if isCollaborative(input) {
			fields = append(fields, input.Field.Column)
		}
	}

	return fields
}

// isCollaborative reports whether input is a collaborative editor.
func isCollaborative(input bind.Input) bool {
	return input.Content != nil && input.Content.Collaborative
}

// joinDocument returns the key of the record whose route key is routeKey,
// as text, when the user on ctx may join the document of its collaborative
// field field: the policy lets them update the record, within their scope,
// its form isn't locked, and the field is theirs to write on the edit page
// as it opens on the record's saved values, neither hidden from them nor
// read-only for them, nor hidden or disabled by its conditions. A field that
// isn't a collaborative editor is a 404, and a denial a 403. An upload of
// an attachment for the document asks the same.
func (r *Resource[M, U]) joinDocument(ctx context.Context, routeKey, field string) (string, error) {
	at := slices.IndexFunc(r.inputs, func(input bind.Input) bool { return input.Field.Column == field && isCollaborative(input) })
	if at < 0 {
		return "", web.Errorf(http.StatusNotFound, "Not Found")
	}
	forbidden := web.Errorf(http.StatusForbidden, "Forbidden")
	input := r.inputs[at]
	if !input.Writes(schema.OperationEdit) {
		return "", forbidden
	}
	record, err := r.Find(ctx, routeKey)
	if err != nil {
		return "", err
	}
	if err := r.Authorize(ctx, schema.RecordAbilityUpdate, record); err != nil {
		return "", err
	}
	if locked, err := r.lockedForm(ctx, record); err != nil || locked != nil {
		return "", cmpError(err, forbidden)
	}
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return "", err
	}
	if access.IsHidden(field) || access.IsLocked(field) {
		return "", forbidden
	}
	attributes, err := r.Attributes(ctx, record)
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
	states, _, settled := bind.ResolveStates(r.inputs, values, schema.OperationEdit, access)
	conditions := input.Conditions
	hidden := conditions.VisibleWhen != nil && !conditions.VisibleWhen.Evaluate(values) || conditions.HiddenWhen != nil && conditions.HiddenWhen.Evaluate(values)
	if !settled || states.IsExcluded(field) || hidden {
		return "", forbidden
	}
	key, err := r.RecordKey(record)

	return fmt.Sprint(key), err
}

// cmpError returns err, or else fallback.
func cmpError(err, fallback error) error {
	if err != nil {
		return err
	}

	return fallback
}

// joinDocument returns the document of field of resource's record whose
// route key is routeKey, when the panel keeps drafts and the user on ctx may
// join it.
func (p *Panel[U]) joinDocument(ctx context.Context, resource AnyResource, routeKey, field string) (Document, error) {
	joined, ok := resource.(interface {
		joinDocument(ctx context.Context, routeKey, field string) (string, error)
	})
	if p.collaboration.drafts == nil || !ok {
		return Document{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	key, err := joined.joinDocument(ctx, routeKey, field)

	return Document{Panel: p.path, Resource: resource.Labels().Slug, Key: key, Field: field}, err
}

// collaborationRoutes registers the sync route of the collaborative fields'
// documents of pages' resource, in a panel that keeps drafts:
// GET {record}/fields/{field}/collaboration, the draft beyond the browser's
// ?state_vector=, and POST, which merges an update into it.
func (p *Panel[U]) collaborationRoutes(route *routing.Router, pages *resourcePages[U]) {
	collaborative, ok := pages.resource.(interface{ collaborativeFields() []string })
	if p.collaboration.drafts == nil || !ok || len(collaborative.collaborativeFields()) == 0 {
		return
	}
	in := func(handle func(*web.Request, Document) *web.Response) web.Handler {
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
	route.Get("/{record}/fields/{field}/collaboration", in(p.showDraft)).Name("fields.collaboration.show")
	route.Post("/{record}/fields/{field}/collaboration", in(p.syncDraft)).Name("fields.collaboration.update")
}

// showDraft answers the document's draft, a CollaborationSync: what it
// holds beyond ?state_vector=, a Yjs state vector in base64, or all of it
// without one, and null before the document has a draft.
func (p *Panel[U]) showDraft(r *web.Request, document Document) *web.Response {
	draft, err := p.collaboration.drafts.Find(r, document)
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
			return web.Fail(invalidUpdate())
		}
		vector, err := crdt.DecodeStateVectorV1(encoded)
		if err != nil {
			return web.Fail(invalidUpdate())
		}
		if update, err = crdt.DiffUpdateV1(draft.State, vector); err != nil {
			return web.Fail(invalidUpdate())
		}
	}

	return web.JSON(schema.CollaborationSync{Update: new(base64.StdEncoding.EncodeToString(update))})
}

// syncDraft merges the CollaborationUpdate that the request sends into the
// document's draft, and relays it to the others in a panel that the
// browsers are connected to: an initial update starts the draft, unless
// another browser started it first. It answers whether the draft took the
// update, a CollaborationAccepted; one that it didn't take tells the
// browser to sync again. An update that isn't one of Yjs's is a 422.
func (p *Panel[U]) syncDraft(r *web.Request, document Document) *web.Response {
	sent, err := r.JSON[schema.CollaborationUpdate]()
	if err != nil {
		return web.Fail(invalidUpdate())
	}
	update, err := base64.StdEncoding.DecodeString(sent.Update)
	if err != nil {
		return web.Fail(invalidUpdate())
	}
	if _, err := crdt.EncodeStateVectorFromUpdate(update); err != nil {
		return web.Fail(invalidUpdate())
	}
	var accepted bool
	if sent.Initial != nil && *sent.Initial {
		accepted, err = p.collaboration.drafts.Create(r, document, update)
	} else {
		accepted, err = mergeDraft(r, p.collaboration.drafts, document, update)
	}
	if err != nil {
		return web.Fail(err)
	}
	if accepted && p.broadcasting.isConnected() {
		p.relay(broadcast.ToOthers(r), document, update)
	}

	return web.JSON(schema.CollaborationAccepted{Accepted: accepted})
}

// mergeDraft merges update into the document's draft, again over a draft
// that another update changed since it was read, and reports whether the
// draft took it: not when it is gone, as a prune leaves it.
func mergeDraft(ctx context.Context, drafts CollaborationDraftStore, document Document, update []byte) (bool, error) {
	for range mergeAttempts {
		draft, err := drafts.Find(ctx, document)
		if err != nil || draft == nil {
			return false, err
		}
		merged, err := crdt.MergeUpdatesV1(draft.State, update)
		if err != nil {
			return false, invalidUpdate()
		}
		replaced, err := drafts.Replace(ctx, document, draft.Version, merged)
		if err != nil || replaced {
			return replaced, err
		}
	}

	return false, changedMeanwhile(document)
}

// changedMeanwhile is the error of a draft that kept changing under its
// merges.
func changedMeanwhile(document Document) error {
	return fmt.Errorf("halogen: the draft of %s of the record %s changed under %d merges in a row", document.Field, document.Key, mergeAttempts)
}

// relay tells the document's browsers of update, which its draft took, on
// its channel under the tenant of ctx's request: the others than the one
// that sent it when ctx excludes its socket, as its own document already
// holds it. A relay that fails is reported, and the browsers catch up as
// they next sync.
func (p *Panel[U]) relay(ctx context.Context, document Document, update []byte) {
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

// collaborationChannel returns the name of the channel of the document of
// field of the record whose primary key is key, of the resource slug, in the
// panel at path, under the tenant whose segment is tenant, without its
// private- prefix: halogen-collaboration.admin.forge.posts.42.content.
func collaborationChannel(path, tenant, slug, key, field string) string {
	return "halogen-collaboration." + panelSegment(path, tenant) + "." + channelSegment(slug) + "." + key + "." + field
}

// mayJoinChannel reports whether the user may subscribe to the channel of
// a document, which its record's primary key names: when it is under the
// endpoint's tenant and they may join the document. A nested resource's
// channel names its path under the parent record, whose parent the user
// must be able to view.
func (p *Panel[U]) mayJoinChannel(r *web.Request) (bool, error) {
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
	finds, ok := resource.(interface {
		findByKey(ctx context.Context, key string) (any, error)
	})
	if !ok {
		return false, nil
	}
	record, err := finds.findByKey(r, r.PathValue("key"))
	if isPermanent(err) {
		return false, nil
	}
	if err != nil {
		return false, err
	}
	routeKey, err := resource.RouteKey(record)
	if err != nil {
		return false, err
	}
	document, err := p.joinDocument(r, resource, routeKey, r.PathValue("field"))
	if isPermanent(err) {
		return false, nil
	}

	return err == nil && document.Key == r.PathValue("key"), err
}

// invalidUpdate is the error of bytes that aren't one of Yjs's updates.
func invalidUpdate() error {
	return web.Errorf(http.StatusUnprocessableEntity, "The update isn't a Yjs update.")
}

// attachment is an attachment of a collaborative document that a save
// stored: its path, and the URL that shows it, the file's public URL or, on
// a private disk, a signed URL that expires, empty without one.
type attachment struct {
	path string
	url  string
}

// attachedDocuments is what a save of a record settles in its
// collaborative documents' drafts: the record's primary key, whose
// documents hold their uploads, the attachments that the save stored, by
// field and then by token, and the uploads that they were, by token, which
// wait until the drafts hold their stored paths.
type attachedDocuments struct {
	key       string
	documents map[string]map[string]attachment
	waiting   map[string]storedFile
}

// attachedKey is the context key of the attachments that a save settles.
type attachedKey struct{}

// uploadDocument returns the primary key of the record whose collaborative
// document an upload for field is, "" for any other upload: the document of
// a record's collaborative editor holds its uploads, which any of its
// editors' saves takes, once the user may join it.
func (p *Panel[U]) uploadDocument(r *web.Request, sent uploadRequest, field bind.Input) (string, error) {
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

// holds reports whether the save may take token: one that the
// collaborative document of the record that it saves holds, or else one
// that its session uploaded.
func (s *settling) holds(token files.Token) bool {
	if token.Document != "" {
		return s.attached != nil && s.attached.key != "" && token.Document == s.attached.key
	}

	return s.session != "" && token.Session == s.session
}

// attach records the upload that id stood for, which the save stored at
// destination, when the collaborative document of the field at path holds
// it, with the URL that shows it.
func (s *settling) attach(upload *files.Upload, path, id, destination string) {
	token, ok := files.Read(s.req, id)
	if !ok || token.Document == "" || s.attached == nil || token.Document != s.attached.key {
		return
	}
	stored := attachment{path: destination}
	if url, err := upload.Storage.URL(s.req, destination); err == nil {
		stored.url = url
	}
	if s.attached.documents == nil {
		s.attached.documents = map[string]map[string]attachment{}
	}
	if s.attached.documents[path] == nil {
		s.attached.documents[path] = map[string]attachment{}
	}
	s.attached.documents[path][id] = stored
}

// settleAttachments puts the attachments that a save of the record of the
// resource slug stored in its collaborative fields' drafts: each image that
// holds one of their tokens holds its path and its URL instead, and the
// change reaches every open editor of the document, the saver's too, so
// that the next save sends the stored path rather than a spent token. The
// uploads that the tokens stood for go once their draft holds the paths. A
// draft that can't be settled, as when its store fails or other updates
// keep overtaking it, is reported, as the save stands, and its uploads stay
// with it, so that the next save takes its tokens again.
func (p *Panel[U]) settleAttachments(ctx context.Context, slug string, attached *attachedDocuments) {
	unsettled := map[string]bool{}
	if p.collaboration.drafts != nil && attached.key != "" {
		for field, attachments := range attached.documents {
			document := Document{Panel: p.path, Resource: slug, Key: attached.key, Field: field}
			update, err := settleDraft(ctx, p.collaboration.drafts, document, attachments)
			switch {
			case err != nil:
				laravel.Report(ctx, err)
				for token := range attachments {
					unsettled[token] = true
				}
			case update != nil && p.broadcasting.isConnected():
				p.relay(ctx, document, update)
			}
		}
	}
	for token, upload := range attached.waiting {
		if !unsettled[token] {
			deleteAll(ctx, []storedFile{upload})
		}
	}
}

// settleDraft puts attachments in the document's draft, again over a draft
// that another update changed since it was read, and returns the update that
// did it: none when the draft is gone or holds none of their tokens.
func settleDraft(ctx context.Context, drafts CollaborationDraftStore, document Document, attachments map[string]attachment) ([]byte, error) {
	for range mergeAttempts {
		draft, err := drafts.Find(ctx, document)
		if err != nil || draft == nil {
			return nil, err
		}
		update, err := settledImages(draft.State, attachments)
		if err != nil || update == nil {
			return nil, err
		}
		merged, err := crdt.MergeUpdatesV1(draft.State, update)
		if err != nil {
			return nil, err
		}
		replaced, err := drafts.Replace(ctx, document, draft.Version, merged)
		if err != nil {
			return nil, err
		}
		if replaced {
			return update, nil
		}
	}

	return nil, changedMeanwhile(document)
}

// settledImages returns the update that makes each image of the document
// state whose id is the token of one of attachments hold the attachment's
// path in its id, and its URL in its src, or no src without one: none when
// no image holds one of the tokens.
func settledImages(state []byte, attachments map[string]attachment) ([]byte, error) {
	doc := crdt.New()
	if err := crdt.ApplyUpdateV1(doc, state, nil); err != nil {
		return nil, err
	}
	before := doc.StateVector()
	settled := false
	doc.Transact(func(txn *crdt.Transaction) {
		for _, image := range images(txn.GetXmlFragment(collaborationFragment)) {
			token, _ := image.GetAttributeValue("id")
			text, ok := token.(string)
			if !ok {
				continue
			}
			stored, ok := attachments[text]
			if !ok {
				continue
			}
			settled = true
			image.SetAttribute(txn, "id", stored.path)
			if stored.url != "" {
				image.SetAttribute(txn, "src", stored.url)
			} else {
				image.DeleteAttribute(txn, "src")
			}
		}
	})
	if !settled {
		return nil, nil
	}

	return crdt.EncodeStateAsUpdateV1(doc, before), nil
}

// images returns the images of fragment at any depth, in document order.
func images(fragment *crdt.YXmlFragment) []*crdt.YXmlElement {
	var found []*crdt.YXmlElement
	for _, node := range fragment.Children() {
		element, ok := node.(*crdt.YXmlElement)
		if !ok {
			continue
		}
		if element.NodeName == "image" {
			found = append(found, element)
		}
		found = append(found, images(&element.YXmlFragment)...)
	}

	return found
}
