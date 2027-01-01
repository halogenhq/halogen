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
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

type listArguments struct {
	Resource  string                    `json:"resource"`
	Parent    *recordKey                `json:"parent,omitzero" jsonschema:"For a nested resource, the key of the parent record."`
	Tab       *string                   `json:"tab,omitzero" jsonschema:"A tab, by name."`
	Lens      *string                   `json:"lens,omitzero" jsonschema:"A lens, by name, in place of a tab."`
	Search    *string                   `json:"search,omitzero" jsonschema:"Words that each record matches."`
	Filters   map[string]jsontext.Value `json:"filters,omitzero" jsonschema:"Values by filter name, as describe-resources gives their schemas."`
	Sort      *string                   `json:"sort,omitzero" jsonschema:"Comma-separated columns, each after a - for descending order."`
	Group     *string                   `json:"group,omitzero" jsonschema:"A group, by name, after a - for descending order."`
	Summaries bool                      `json:"summaries,omitzero" jsonschema:"Include the columns' summaries."`
	PerPage   *int                      `json:"per_page,omitzero"`
	Cursor    *string                   `json:"cursor,omitzero" jsonschema:"The previous page's next value. Omit the other list options."`
}

// listedRecord is a record of a list, with the page where the user opens it, null for none.
type listedRecord struct {
	ListedRecord
	URL *string `json:"url"`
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

// query is the list that the arguments ask for, as the query string of the list's page has it.
func (a listArguments) query() url.Values {
	asked := url.Values{}
	for name, text := range map[string]*string{"tab": a.Tab, "lens": a.Lens, "search": a.Search, "sort": a.Sort, "group": a.Group} {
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
	listed, models, err := e.listPage(r, asked.query(), asked.Cursor, asked.Summaries)
	if err != nil {
		return toolReply{}, err
	}
	records := make([]listedRecord, len(listed.Records))
	for i, record := range listed.Records {
		records[i].ListedRecord = record
		if records[i].URL, err = e.pageOf(e.within(r), models[i]); err != nil {
			return toolReply{}, err
		}
	}
	answer := listOutput{
		Resource: asked.Resource, Records: records, Count: listed.Count, CountIsCapped: listed.IsCountCapped, Summaries: listed.Summaries,
	}
	if listed.Next != "" {
		answer.Next = &listed.Next
	}
	if listed.Groups != nil {
		answer.Groups = &listed.Groups
	}

	return answered(fmt.Sprintf("a page of the records of `%s`", asked.Resource), answer)
}

// textIn is a value's text: a string's own, or a number's or a boolean's JSON.
func textIn(value jsontext.Value) (string, bool) {
	switch value.Kind() {
	case 't', 'f':
		return string(value), true
	}

	return keyIn(value)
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
	Resource string     `json:"resource"`
	Parent   *recordKey `json:"parent,omitzero" jsonschema:"For a nested resource, the key of the parent record."`
	Key      recordKey  `json:"key" jsonschema:"The record's key."`
	Field    *string    `json:"field,omitzero" jsonschema:"One attribute to read whole."`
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
	URL        *string               `json:"url"`
	Attributes schema.ResourceRecord `json:"attributes"`
	Version    *schema.StoredVersion `json:"version"`
	Related    []RelatedRecord       `json:"related"`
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
			return toolReply{}, newToolError("invalid", "The record has no attribute `%s` that you may read.%s", *asked.Field, offered("attributes", slices.Sorted(maps.Keys(read.attributes))))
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
	if answer.URL, err = e.pageOf(e.within(r), read.record); err != nil {
		return toolReply{}, err
	}
	answer.Related, err = e.related(r, read.record, func(related *resource, one any) (bool, error) {
		decided, err := can(r, b.caller, related, through(bind.InterfaceAI, bind.OperationRead, ""), one)
		return decided.kind == allowed, err
	})
	if err != nil {
		return toolReply{}, err
	}

	return answered(about, answer)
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
	URL      *string           `json:"url"`
	Details  map[string]string `json:"details"`
}

// The resources whose records the search finds. A nested resource's record is read through its parent's, which a hit
// doesn't name.
func (b *toolbox) isSearched(res *resource) bool {
	return !res.isNested() && slices.Contains(b.panel.searched(), res)
}

func (b *toolbox) searchRecords(r *web.Request, asked searchArguments) (toolReply, error) {
	var searches []search[[]searchHit]
	for _, res := range b.panel.reachable(r) {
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
	found, _, err := e.resource.searchRecords(ctx, strings.TrimSpace(text))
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
		if hit.URL, err = e.pageOf(ctx, one.record); err != nil {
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
	Resource string                    `json:"resource"`
	Parent   *recordKey                `json:"parent,omitzero" jsonschema:"For a nested resource, the key of the parent record."`
	Values   map[string]jsontext.Value `json:"values" jsonschema:"The fields to save, by name."`
}

type savedOutput struct {
	Resource string `json:"resource"`
	Key      string `json:"key"`
	Title    string `json:"title"`
	// URL is the page where the user opens the record, null for none, and Version what the next write of it sends back,
	// null for a record that keeps none.
	URL     *string               `json:"url"`
	Saved   bool                  `json:"saved"`
	Version *schema.StoredVersion `json:"version"`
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

	answer := savedOutput{Resource: slug, Key: key, Title: title, Saved: true}
	if answer.URL, err = e.pageOf(ctx, record); err != nil {
		return toolReply{}, err
	}
	if !e.resource.withoutVersionCheck {
		version, err := e.resource.formVersion(ctx, record)
		if err != nil {
			return toolReply{}, err
		}
		answer.Version = &version
	}

	return answered(about, answer)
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
	record, err := e.create(r, values, nil)
	if err != nil {
		return toolReply{}, refusesWhole("values", err)
	}

	return e.saved(r, fmt.Sprintf("the record that was created in `%s`", asked.Resource), asked.Resource, record)
}

type updateArguments struct {
	Resource string                    `json:"resource"`
	Parent   *recordKey                `json:"parent,omitzero" jsonschema:"For a nested resource, the key of the parent record."`
	Key      recordKey                 `json:"key" jsonschema:"The record's key."`
	Version  jsontext.Value            `json:"version" jsonschema:"The record's version, as it was read."`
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
			return toolReply{}, refusedInput("version", "This write requires the record's `version`, as get-record gave it.")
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
	err = e.update(r, record, values, version, nil)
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
	Resource string     `json:"resource"`
	Parent   *recordKey `json:"parent,omitzero" jsonschema:"For a nested resource, the key of the parent record."`
	Key      recordKey  `json:"key" jsonschema:"The record's key."`
	// Version is the record's as get-record gave it, whose change since refuses the delete.
	Version jsontext.Value `json:"version,omitzero" jsonschema:"The record's version, as it was read. A change since then refuses the delete."`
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
		title, err := e.viewedTitle(r, record)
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
