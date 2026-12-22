package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"net/http"
	"net/url"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/crypt"
	"go.laravel.com/date"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

type listArguments struct {
	Resource  string                    `json:"resource" jsonschema:"The resource slug from describe-resources."`
	Parent    *recordKey                `json:"parent,omitzero" jsonschema:"For a nested resource, the key of the parent record."`
	Read      *string                   `json:"read,omitzero" jsonschema:"A read named by describe-resources: one of the list's tabs or lenses."`
	Search    *string                   `json:"search,omitzero" jsonschema:"Words that each record matches."`
	Filters   map[string]jsontext.Value `json:"filters,omitzero" jsonschema:"Values by filter name, following the schemas in describe-resources."`
	Sort      *string                   `json:"sort,omitzero" jsonschema:"Comma-separated columns. Prefix a column with - for descending order."`
	Group     *string                   `json:"group,omitzero" jsonschema:"A group name. Prefix it with - for descending order."`
	Summaries bool                      `json:"summaries,omitzero" jsonschema:"Include column summaries."`
	PerPage   *int                      `json:"per_page,omitzero"`
	Cursor    *string                   `json:"cursor,omitzero" jsonschema:"The previous page's next value. Omit the other list options."`
}

type listOutput struct {
	Resource      string                 `json:"resource"`
	Records       []listedRecord         `json:"records"`
	Count         *int64                 `json:"count"`
	CountIsCapped bool                   `json:"countIsCapped"`
	Next          *string                `json:"next"`
	Groups        *[]schema.RecordGroup  `json:"groups"`
	Summaries     *schema.TableSummaries `json:"summaries"`
}

type listedRecord struct {
	Key        string                `json:"key"`
	Title      *string               `json:"title"`
	Attributes schema.ResourceRecord `json:"attributes"`
	// Version is what a run of an action that requires versions sends back, on a list that has one.
	Version *schema.RecordVersion `json:"version,omitzero"`
}

// query is the list that the arguments ask for, as the query string of the list's page has it.
func (a listArguments) query() url.Values {
	asked := url.Values{}
	for name, text := range map[string]*string{"read": a.Read, "search": a.Search, "sort": a.Sort, "group": a.Group} {
		if text != nil {
			asked.Set(name, *text)
		}
	}
	for name, value := range a.Filters {
		key := "filter[" + name + "]"
		// A filter without a value is still checked by its name.
		asked.Add(key, "")
		filterParams(asked, key, value)
	}
	if a.PerPage != nil {
		asked.Set("per_page", strconv.Itoa(*a.PerPage))
	}

	return asked
}

func (b *toolbox) listRecords(r *web.Request, asked listArguments) (toolReply, error) {
	e, err := b.target(r, asked.Resource, asked.Parent, bind.OperationList, "")
	if err != nil {
		return toolReply{}, err
	}
	query := asked.query()
	if asked.Cursor != nil {
		if len(query) > 0 {
			return toolReply{}, invalidAt("cursor", "A cursor reads on the list it came from: send it alone.")
		}
		if query, err = b.readCursor(r, e, *asked.Cursor); err != nil {
			return toolReply{}, err
		}
	}
	reads := maps.Clone(query)
	if asked.Summaries {
		reads.Set("summaries", "true")
	}
	request := e.within(listRequest(r, reads))
	listed, err := e.list(request)
	if err != nil {
		return toolReply{}, err
	}
	answer := listOutput{Resource: asked.Resource, Records: []listedRecord{}, Summaries: listed.page.Summaries}
	if listed.page.Groups != nil {
		answer.Groups = &listed.page.Groups
	}
	list, _ := e.listFor(reads)
	if err := answer.page(listed.page.Page, list.resource.resolved.list.CountLimit); err != nil {
		return toolReply{}, err
	}
	following, ok, err := followingPage(listed.page.Page, query)
	if err != nil {
		return toolReply{}, err
	}
	if ok {
		cursor, err := b.cursor(r, e, following)
		if err != nil {
			return toolReply{}, err
		}
		answer.Next = &cursor
	}
	declared, err := list.resource.declaredFor(request)
	if err != nil {
		return toolReply{}, err
	}
	labels, err := labelsIn(declared.Table.Columns, "labels")
	if err != nil {
		return toolReply{}, err
	}
	versioned := !e.resource.withoutVersionCheck &&
		(hasEditableCells(declared.Table) || slices.ContainsFunc(bind.Actions(e.pages().placed(placeToolbar)), requiresVersion))
	for i, row := range listed.rows {
		key, _ := textIn(row[e.resource.resolved.routeKey])
		title := e.rowTitle(row)
		attributes, err := labels.attributes(e.shaped(row))
		if err != nil {
			return toolReply{}, err
		}
		record := listedRecord{Key: key, Title: title, Attributes: attributes}
		if versioned && i < len(listed.records) && listed.records[i] != nil {
			version, err := e.resource.formVersion(request, listed.records[i])
			if err != nil {
				return toolReply{}, err
			}
			record.Version = &version
		}
		answer.Records = append(answer.Records, record)
	}

	return answered(fmt.Sprintf("a page of the records of `%s`", asked.Resource), answer)
}

// page reads how many records match. Past its limit, the count tells only that more match than the limit (D42), and a
// list that counts none has no total.
func (o *listOutput) page(page map[string]jsontext.Value, limit int) error {
	if total, ok := page["total"]; ok {
		if err := json.Unmarshal(total, &o.Count); err != nil {
			return err
		}
	}
	if o.Count != nil && limit > 0 && *o.Count > int64(limit) {
		o.Count, o.CountIsCapped = new(int64(limit)), true
	}

	return nil
}

func followingPage(page map[string]jsontext.Value, query url.Values) (url.Values, bool, error) {
	var at struct {
		Cursor *string `json:"next_cursor"`
		URL    *string `json:"next_page_url"`
		Page   int     `json:"current_page"`
	}
	if err := remarshal(page, &at); err != nil {
		return nil, false, err
	}
	query.Del("cursor")
	query.Del("page")
	switch {
	case at.Cursor != nil:
		query.Set("cursor", *at.Cursor)
	case at.URL != nil:
		query.Set("page", strconv.Itoa(max(at.Page, 1)+1))
	default:
		return nil, false, nil
	}

	return query, true, nil
}

const cursorLifetime = time.Hour

// listCursor is where a list goes on, sealed, for the user and the list that it came from.
type listCursor struct {
	Workplace string    `json:"workplace"`
	User      string    `json:"user"`
	Resource  string    `json:"resource"`
	Query     string    `json:"query"`
	Expires   time.Time `json:"expires"`
}

func (b *toolbox) cursor(r *web.Request, e exposed, query url.Values) (string, error) {
	return crypt.Encrypt(r, listCursor{
		Workplace: originOf(r, b.panel, "").workplace(), User: auth.ID(r), Resource: e.resource.labels.Slug,
		Query: query.Encode(), Expires: date.Now(r).Add(cursorLifetime),
	})
}

func (b *toolbox) readCursor(r *web.Request, e exposed, sealed string) (url.Values, error) {
	cursor, err := crypt.Decrypt[listCursor](r, sealed)
	if err != nil || cursor.Workplace != originOf(r, b.panel, "").workplace() || cursor.User != auth.ID(r) ||
		cursor.Resource != e.resource.labels.Slug || !cursor.Expires.After(date.Now(r)) {
		return nil, newToolError("expired_cursor", "The cursor has expired or belongs to another list: list the records again.")
	}

	return url.ParseQuery(cursor.Query)
}

// textIn is a value's text: a string's own, or a number's or a boolean's JSON.
func textIn(value jsontext.Value) (string, bool) {
	switch value.Kind() {
	case 't', 'f':
		return string(value), true
	}

	return keyIn(value)
}

// rowTitle is the title that a row carries, from no field that the exposure keeps out.
func (e exposed) rowTitle(row schema.ResourceRecord) *string {
	kept, column := e.exposure().KeptOut, e.resource.resolved.titleColumn
	title, ok := textIn(row[schema.RecordTitle])
	if !ok || kept != nil {
		if column == "" || kept.Holds(column) {
			return nil
		}
		if title, ok = textIn(row[column]); !ok {
			return nil
		}
	}

	return &title
}

// title names the record from no field that the exposure keeps out, or by its key. The resource's own title may be
// computed from one of them.
func (e exposed) title(ctx context.Context, record any) (string, error) {
	if !e.reads() {
		return e.resource.routeKeyOf(record)
	}
	kept := e.exposure().KeptOut
	var title string
	var err error
	if kept == nil {
		title, err = e.resource.recordTitle(ctx, record)
	} else if !kept.Holds(e.resource.resolved.titleColumn) {
		title, err = e.resource.columnTitle(record)
	}
	if err != nil || title != "" {
		return title, err
	}

	return e.resource.routeKeyOf(record)
}

// valueLabels are the labels that the panel shows values by, by the name of the component that shows them and the
// value's text.
type valueLabels map[string]map[string]string

// labelsIn finds the labels of components, whose prop of that name holds them, through their layouts.
func labelsIn(components any, prop string) (valueLabels, error) {
	var tree any
	if err := remarshal(components, &tree); err != nil {
		return nil, err
	}
	labels := valueLabels{}
	labels.collect(tree, prop)

	return labels, nil
}

func (l valueLabels) collect(tree any, prop string) {
	switch tree := tree.(type) {
	case map[string]any:
		name, ok := tree["name"].(string)
		if !ok {
			for _, member := range tree {
				l.collect(member, prop)
			}
			return
		}
		labelled, _ := tree[prop].([]any)
		for _, choice := range labelled {
			choice, _ := choice.(map[string]any)
			label, ok := choice["label"].(string)
			if value, sent := choice["value"]; ok && sent {
				if l[name] == nil {
					l[name] = map[string]string{}
				}
				l[name][versionText(value)] = label
			}
		}
	case []any:
		for _, item := range tree {
			l.collect(item, prop)
		}
	}
}

type labelledValue struct {
	Value jsontext.Value `json:"value"`
	Label string         `json:"label"`
}

// value is the value of name beside the label that the panel shows for it, which a model reads best.
func (l valueLabels) value(name string, value jsontext.Value) (jsontext.Value, error) {
	text, ok := textIn(value)
	if !ok {
		return value, nil
	}
	label, ok := l[name][text]
	if !ok {
		return value, nil
	}

	return json.Marshal(labelledValue{value, label})
}

// attributes are the record's beside their labels, with the long texts cut.
func (l valueLabels) attributes(record schema.ResourceRecord) (schema.ResourceRecord, error) {
	labelled := make(schema.ResourceRecord, len(record))
	for name, value := range record {
		var err error
		if labelled[name], err = l.value(name, value); err != nil {
			return nil, err
		}
	}

	return truncatedAll(labelled)
}

type getArguments struct {
	Resource string     `json:"resource" jsonschema:"The resource slug from describe-resources."`
	Parent   *recordKey `json:"parent,omitzero" jsonschema:"For a nested resource, the key of the parent record."`
	Key      recordKey  `json:"key" jsonschema:"The record key from list-records, get-record or search-records."`
	Field    *string    `json:"field,omitzero" jsonschema:"One attribute to read in full."`
}

type fieldOutput struct {
	Resource string         `json:"resource"`
	Key      string         `json:"key"`
	Field    string         `json:"field"`
	Value    jsontext.Value `json:"value"`
}

type recordOutput struct {
	Resource   string                `json:"resource"`
	Key        string                `json:"key"`
	Title      string                `json:"title"`
	Attributes schema.ResourceRecord `json:"attributes"`
	Version    *schema.RecordVersion `json:"version"`
	Related    []relatedRecord       `json:"related"`
}

type relatedRecord struct {
	Field    string `json:"field"`
	Resource string `json:"resource"`
	Key      string `json:"key"`
}

func (b *toolbox) getRecord(r *web.Request, asked getArguments) (toolReply, error) {
	e, err := b.target(r, asked.Resource, asked.Parent, bind.OperationRead, "")
	if err != nil {
		return toolReply{}, err
	}
	read, err := e.read(r, string(asked.Key))
	if err != nil {
		return toolReply{}, err
	}
	labels, err := labelsIn(read.shown.Form.Components, "options")
	if infolist := read.shown.Infolist; infolist != nil {
		labels, err = labelsIn(infolist, "labels")
	}
	if err != nil {
		return toolReply{}, err
	}
	about := fmt.Sprintf("the record `%s` of `%s`", read.key, asked.Resource)
	if asked.Field != nil {
		value, ok := read.attributes[*asked.Field]
		if !ok {
			return toolReply{}, newToolError("invalid", "The record has no attribute `%s` that you may read: get-record without `field` lists them.", *asked.Field)
		}
		if value, err = labels.value(*asked.Field, value); err != nil {
			return toolReply{}, err
		}
		return answered(about, fieldOutput{Resource: asked.Resource, Key: read.key, Field: *asked.Field, Value: value})
	}
	answer := recordOutput{Resource: asked.Resource, Key: read.key}
	if answer.Attributes, err = labels.attributes(read.attributes); err != nil {
		return toolReply{}, err
	}
	if !e.resource.withoutVersionCheck {
		answer.Version = &read.version
	}
	if answer.Title, err = e.title(r, read.record); err != nil {
		return toolReply{}, err
	}
	if answer.Related, err = b.related(r, e, read.record); err != nil {
		return toolReply{}, err
	}

	return answered(about, answer)
}

// relations are the relationships of the resource's model that a program may learn the related record's key from, each
// with the resource that shows the related records to it.
func (b *toolbox) relations(r *web.Request, e exposed) (map[string]relatedResource, error) {
	access, err := e.resource.readerAccess(r, programReader)
	if err != nil {
		return nil, err
	}
	reachable := b.reachable(r)
	relations := map[string]relatedResource{}
	for relation := range bind.BelongsTo(e.resource.modelType()) {
		column := relation.ForeignKey
		if relation.OwnerKey == "" || e.exposure().KeptOut.Holds(column) || access.IsHidden(column) {
			continue
		}
		if related, ok := b.panel.linkedResourceOf(relation.Related); ok && slices.Contains(reachable, related) {
			relations[column] = relatedResource{related, relation.OwnerKey}
		}
	}

	return relations, nil
}

type relatedResource struct {
	resource *resource
	ownerKey string
}

// addMorphs adds the polymorphic relationships of the resource's form to relations, each with the resource of the type
// that the record holds.
func (b *toolbox) addMorphs(r *web.Request, e exposed, record any, relations map[string]relatedResource) error {
	access, err := e.resource.readerAccess(r, programReader)
	if err != nil {
		return err
	}
	for _, input := range e.resource.resolved.inputs {
		column := input.Field.Column
		if input.Morph == nil || e.exposure().KeptOut.Holds(column) || access.IsHidden(column) {
			continue
		}
		kind, err := columnValue(record, input.Morph.Kind.Column)
		if err != nil {
			return err
		}
		chosen := input.OfMorph(keyText(reflect.ValueOf(kind)))
		if chosen.Related == nil {
			continue
		}
		if related, ok := b.panel.linkedResourceOf(chosen.Related); ok && slices.Contains(b.reachable(r), related) {
			relations[column] = relatedResource{related, related.resolved.keyColumn}
		}
	}

	return nil
}

// related names the records that the record belongs to, which get-record would let the caller read.
func (b *toolbox) related(r *web.Request, e exposed, record any) ([]relatedRecord, error) {
	related := []relatedRecord{}
	if e.resource.isStored() {
		return related, nil
	}
	relations, err := b.relations(r, e)
	if err != nil {
		return nil, err
	}
	if err := b.addMorphs(r, e, record, relations); err != nil {
		return nil, err
	}
	for _, column := range slices.Sorted(maps.Keys(relations)) {
		of := relations[column]
		if _, ok := bind.ColumnField(e.resource.model.Type(), column); !ok {
			continue
		}
		value, err := columnValue(record, column)
		if err != nil {
			return nil, err
		}
		if held := reflect.ValueOf(value); held.Kind() == reflect.Pointer {
			if held.IsNil() {
				continue
			}
			value = held.Elem().Interface()
		}
		found, err := of.resource.includingTrash(r).WhereIn(of.ownerKey, []any{value}).Get(r)
		if err != nil {
			return nil, err
		}
		for _, one := range found {
			decided, err := can(r, b.caller, of.resource, through(bind.InterfaceAI, bind.OperationRead, ""), one)
			if err != nil {
				return nil, err
			}
			if decided.kind != allowed {
				continue
			}
			key, err := of.resource.routeKeyOf(one)
			if err != nil {
				return nil, err
			}
			related = append(related, relatedRecord{Field: column, Resource: of.resource.labels.Slug, Key: key})
		}
	}

	return related, nil
}

type searchArguments struct {
	Query string `json:"query"`
}

type searchOutput struct {
	Results []searchHit `json:"results"`
}

type searchHit struct {
	Resource string            `json:"resource"`
	Key      string            `json:"key"`
	Title    string            `json:"title"`
	Details  map[string]string `json:"details"`
}

// The resources whose records the search finds. A nested resource's record is read through its parent's, which a hit
// doesn't name.
func (b *toolbox) isSearched(res *resource) bool {
	return !res.isNested() && slices.Contains(b.panel.searched(), res)
}

func (b *toolbox) searchRecords(r *web.Request, asked searchArguments) (toolReply, error) {
	var searches []search[[]searchHit]
	for _, res := range b.reachable(r) {
		if !b.isSearched(res) {
			continue
		}
		open, err := b.can(r, res, bind.OperationSearch, "")
		if err != nil {
			return toolReply{}, err
		}
		if open {
			e := exposed{panel: b.panel, resource: res, at: bind.InterfaceAI}
			searches = append(searches, search[[]searchHit]{"resource", res.labels.Slug, func(ctx context.Context) ([]searchHit, error) {
				return e.search(e.narrowed(ctx), asked.Query)
			}})
		}
	}
	found, err := searchAll(r, searches)
	if err != nil {
		return toolReply{}, err
	}

	return answered("the records that the search found", searchOutput{Results: append([]searchHit{}, slices.Concat(found...)...)})
}

// search finds the records that the user may read. A title or a detail that a function computes may read a field that
// the exposure keeps out.
func (e exposed) search(ctx context.Context, text string) ([]searchHit, error) {
	found, err := e.resource.searchRecords(ctx, strings.TrimSpace(text))
	if err != nil {
		return nil, err
	}
	whole, shown := e.exposure().KeptOut == nil, e.resource.search
	var hits []searchHit
	for _, one := range found {
		if ok, err := isAllowed(e.resource.authorize(ctx, schema.RecordAbilityView, one.record)); err != nil {
			return nil, err
		} else if !ok {
			continue
		}
		hit := searchHit{Resource: e.resource.labels.Slug, Details: map[string]string{}}
		if hit.Key, err = e.resource.routeKeyOf(one.record); err != nil {
			return nil, err
		}
		if whole && shown.title != nil {
			hit.Title = shown.title(ctx, one.record)
		} else if hit.Title, err = e.title(ctx, one.record); err != nil {
			return nil, err
		}
		if whole && shown.details != nil {
			for _, detail := range shown.details(ctx, one.record) {
				hit.Details[detail.Label] = detail.Value
			}
		}
		hits = append(hits, hit)
	}

	return hits, nil
}

type createArguments struct {
	Resource string                    `json:"resource" jsonschema:"The resource slug from describe-resources."`
	Parent   *recordKey                `json:"parent,omitzero" jsonschema:"For a nested resource, the key of the parent record."`
	Values   map[string]jsontext.Value `json:"values" jsonschema:"The fields to save, by name."`
}

type savedOutput struct {
	Resource string `json:"resource"`
	Key      string `json:"key"`
	Title    string `json:"title"`
}

func (e exposed) saved(ctx context.Context, about, slug string, record any) (toolReply, error) {
	key, err := e.resource.routeKeyOf(record)
	if err != nil {
		return toolReply{}, err
	}
	title, err := e.title(ctx, record)
	if err != nil {
		return toolReply{}, err
	}

	return answered(about, savedOutput{Resource: slug, Key: key, Title: title})
}

func (b *toolbox) createRecord(r *web.Request, asked createArguments) (toolReply, error) {
	e, err := b.target(r, asked.Resource, asked.Parent, bind.OperationCreate, "")
	if err != nil {
		return toolReply{}, err
	}
	values, err := json.Marshal(asked.Values)
	if err != nil {
		return toolReply{}, err
	}
	record, err := e.create(r, values)
	if err != nil {
		return toolReply{}, refusesWhole("values", err)
	}

	return e.saved(r, fmt.Sprintf("the record that was created in `%s`", asked.Resource), asked.Resource, record)
}

type updateArguments struct {
	Resource string                    `json:"resource" jsonschema:"The resource slug from describe-resources."`
	Parent   *recordKey                `json:"parent,omitzero" jsonschema:"For a nested resource, the key of the parent record."`
	Key      recordKey                 `json:"key" jsonschema:"The record key from list-records, get-record or search-records."`
	Version  jsontext.Value            `json:"version" jsonschema:"The version from get-record."`
	Values   map[string]jsontext.Value `json:"values" jsonschema:"The fields to save, by name."`
}

func (b *toolbox) updateRecord(r *web.Request, asked updateArguments) (toolReply, error) {
	e, err := b.target(r, asked.Resource, asked.Parent, bind.OperationUpdate, "")
	if err != nil {
		return toolReply{}, err
	}
	record, err := e.resource.find(e.within(r), string(asked.Key))
	if err != nil {
		return toolReply{}, err
	}
	decided, err := can(r, b.caller, e.resource, through(bind.InterfaceAI, bind.OperationUpdate, ""), record)
	if err == nil {
		err = decidedOn(decided, asked.Resource)
	}
	if err != nil {
		return toolReply{}, err
	}
	version := ""
	if !e.resource.withoutVersionCheck {
		sent, ok := keyIn(asked.Version)
		if !ok || sent == "" {
			return toolReply{}, invalidAt("version", "This write requires the record's `version`, as get-record gave it.")
		}
		current, err := e.resource.formVersion(r, record)
		if err != nil {
			return toolReply{}, err
		}
		if version = current.String(); version != sent {
			return toolReply{}, e.staleRecord(r, string(asked.Key))
		}
	}
	values, err := json.Marshal(asked.Values)
	if err != nil {
		return toolReply{}, err
	}
	err = e.update(r, record, values, version)
	if _, conflict := errors.AsType[*conflictError](err); conflict {
		return toolReply{}, e.staleRecord(r, string(asked.Key))
	}
	if err != nil {
		return toolReply{}, refusesWhole("values", err)
	}

	return e.saved(r, fmt.Sprintf("the record of `%s` that was saved", asked.Resource), asked.Resource, record)
}

// staleRecord refuses a save over a version that the record no longer has, with the record as the user reads it.
func (e exposed) staleRecord(r *web.Request, key string) error {
	stale := newToolError("stale", "Someone saved the record after the version that you sent, so nothing was written. Read its current values, then update it again with its current version if the change still holds.")
	read, err := e.read(r, key)
	switch web.StatusOf(err) {
	case http.StatusForbidden, http.StatusNotFound:
		return stale
	}
	if err != nil {
		return err
	}
	if !e.reads() {
		return stale.with("version", read.version)
	}
	current, err := truncatedAll(read.attributes)
	if err != nil {
		return err
	}

	return stale.with("current", current).with("version", read.version)
}

type deleteArguments struct {
	Resource string     `json:"resource" jsonschema:"The resource slug from describe-resources."`
	Parent   *recordKey `json:"parent,omitzero" jsonschema:"For a nested resource, the key of the parent record."`
	Key      recordKey  `json:"key" jsonschema:"The record key from list-records, get-record or search-records."`
	// Version is the record's as get-record gave it, whose change since refuses the delete.
	Version jsontext.Value `json:"version,omitzero" jsonschema:"The version from get-record. The delete fails as stale once the record changed since."`
}

type deletedOutput struct {
	Resource string `json:"resource"`
	Key      string `json:"key"`
	Deleted  bool   `json:"deleted"`
}

// restores reports whether the caller may take each record of keys out of the trash that a delete of e's resource puts
// it in.
func (e exposed) restores(r *web.Request, keys []string) (bool, error) {
	if !e.resource.hasSoftDeletes() {
		return false, nil
	}
	records, err := e.resource.selection(r, keys)
	if err != nil {
		return false, err
	}
	for _, record := range records {
		// The record isn't in the trash yet, which authorizeRestore asks for.
		if e.resource.asks(r, "restore", e.resource.policy.restore, record) != nil {
			return false, nil
		}
	}

	return true, nil
}

func (b *toolbox) deleteRecord(r *web.Request, asked deleteArguments, approved approval) (toolReply, error) {
	e, err := b.target(r, asked.Resource, asked.Parent, bind.OperationDelete, "")
	if err != nil {
		return toolReply{}, err
	}
	confirmed, err := approved(r)
	if err != nil {
		return toolReply{}, err
	}
	key := string(asked.Key)
	record, err := e.resource.find(e.within(r), key)
	if err != nil {
		return toolReply{}, err
	}
	sent, _ := keyIn(asked.Version)
	run, err := e.readyDelete(r, record, sent)
	if err != nil {
		return toolReply{}, err
	}
	if !confirmed {
		title, err := e.title(r, record)
		if err != nil {
			return toolReply{}, err
		}
		label := b.panel.trans(r, "actions.delete", nil)
		message := b.panel.trans(r, "ai.proposals.record", map[string]string{"action": label, "record": "“" + title + "”"})
		page, err := e.recordActionPage(r, string(bind.BuiltinDelete), key, "")
		if err != nil {
			return toolReply{}, err
		}
		restores, err := e.restores(r, []string{key})
		if err != nil {
			return toolReply{}, err
		}
		asks := &proposal{message: message, page: page, label: label, keys: []string{key}, destructive: true, undoable: restores, version: sent}
		// An approval deletes the record as the user saw it when asked, which a change since refuses.
		if sent == "" && !e.resource.withoutVersionCheck {
			held, err := e.resource.formVersion(r, record)
			if err != nil {
				return toolReply{}, err
			}
			asks.version = held.String()
		}
		return toolReply{proposal: asks}, nil
	}
	if err := run(); errors.Is(err, errStale) {
		return toolReply{}, newToolError("stale", "Someone saved the record after the version that you sent, so nothing was deleted. Read it again, then delete it with its current version if it should still go.")
	} else if err != nil {
		return toolReply{}, err
	}

	return answered(fmt.Sprintf("the record of `%s` that was deleted", asked.Resource), deletedOutput{Resource: asked.Resource, Key: key, Deleted: true})
}
