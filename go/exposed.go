package halogen

import (
	"bytes"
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
	"sync"

	"go.laravel.com/db"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// A page that a program reads holds 50 records at most, whatever the list offers (D49).
const maxExposedPage = 50

// exposed is a resource as one interface opens it to a program that acts as the request's user: the pages' own reads
// and writes, with their policies, scope, hidden fields, rules and hooks, narrowed to what the resource's exposure
// opens and without the fields that it keeps out. There is no second write path.
type exposed struct {
	panel    *panel
	resource *resource
	at       bind.Interface
	// caller is who reads the answers, nil where something else has decided what they read.
	caller *caller
	// unnamed keeps the titles out whatever the caller reads, as of records related to one that they don't.
	unnamed bool
	// address is a record's in the API's answers, under which each of its files is, or nil for another reader.
	address func(key string) string
}

// reads reports whether the caller may read e's records, whose attributes and titles no answer holds else.
func (e exposed) reads() bool {
	return !e.unnamed && (e.caller == nil || e.exposure().Allows(bind.Operation{Kind: bind.OperationRead}) && e.caller.grant.Allows(ai.ScopeRead, e.resource.ownSlug()))
}

func (e exposed) exposure() bind.Exposure {
	return e.resource.exposure(e.panel, e.at)
}

func (e exposed) pages() *resourcePages {
	return (&resourcePages{panel: e.panel, resource: e.resource}).reading()
}

func (e exposed) authorizeView(r *web.Request, record any) error {
	return e.resource.authorize(r, schema.RecordAbilityView, record)
}

type keptOutKey struct{}

type keptOutOf struct {
	slug string
	kept *bind.KeptOut
}

// within narrows the resource's table on the request by what the exposure keeps out, so that no search, filter, sort,
// group or summary reaches it.
func (e exposed) within(r *web.Request) *web.Request {
	if e.exposure().KeptOut == nil {
		return r
	}

	return r.WithContext(e.narrowed(r.Context()))
}

func (e exposed) narrowed(ctx context.Context) context.Context {
	kept := e.exposure().KeptOut
	if kept == nil {
		return ctx
	}

	return context.WithValue(ctx, keptOutKey{}, keptOutOf{e.resource.labels.Slug, kept})
}

func (r *resource) keptOut(ctx context.Context) *bind.KeptOut {
	if of, ok := ctx.Value(keptOutKey{}).(keptOutOf); ok && of.slug == r.labels.Slug {
		return of.kept
	}

	return nil
}

// A program reads none of the members that the pages keep for themselves, such as $title, nor what the exposure keeps
// out.
func (e exposed) shaped(record schema.ResourceRecord) schema.ResourceRecord {
	maps.DeleteFunc(record, func(name string, _ jsontext.Value) bool {
		return strings.HasPrefix(name, "$") || e.exposure().KeptOut.Holds(name)
	})

	return record
}

// uncomputed is values, what the View page shows of record, as a program kept from some fields reads it. A function or
// a hook of the host's may read one of them, which Halogen can't see, so each value is the record's own, as its edit
// page starts with it before any hook, or what an entry shows of the record's relationships. The record's own value may
// be more than the page shows, so it leaves out what the page doesn't: a column that a computed entry of its name or
// MutateBeforeFill may mask, a name that another part of the panel hides and what a VisibleFunc refuses, in a list's
// items too.
func (e exposed) uncomputed(ctx context.Context, record any, values schema.ResourceRecord) (schema.ResourceRecord, error) {
	if e.exposure().KeptOut == nil {
		return values, nil
	}
	own, err := e.resource.editAttributes(ctx, record)
	if err != nil {
		return nil, err
	}
	whole, err := wire.Record(record)
	if err != nil {
		return nil, err
	}
	// The View page left the related records that a policy refuses out of values already.
	access, err := e.resource.readerAccess(ctx, programReader)
	if err != nil {
		return nil, err
	}
	shown := e.resource.resolved.entries.form
	if infolist := e.resource.resolved.entries.infolist; infolist != nil {
		shown = infolist.Entries
	}
	// What an entry shows of a relationship is the page's own value.
	drawn := func(entry bind.Entry) bool {
		return len(entry.Relations) > 0 || entry.Aggregate != nil || entry.Trend != nil
	}
	kept := schema.ResourceRecord{}
	for name, shown := range values {
		if value, ok := own[name]; ok {
			if e.resource.resolved.entries.infolist == nil && e.resource.lifecycle.mutateBeforeFill != nil && !bytes.Equal(value, shown) {
				continue
			}
			kept[name] = value
		} else if value, ok := whole[name]; ok {
			kept[name] = value
		}
	}
	if err := bind.HideRefused(slices.DeleteFunc(slices.Clone(shown), drawn), record, whole, kept, true); err != nil {
		return nil, err
	}
	access.Hiding(bind.Masks(shown)).Hide(kept)
	for _, entry := range shown {
		if value, ok := values[entry.Name]; ok && drawn(entry) {
			kept[entry.Name] = value
		}
	}

	return kept, nil
}

// listFor is the list that a program asks for: the resource's, or its lens's, with what is left of asked. A lens that
// the resource lacks or its VisibleFor keeps from the user, or that comes with a tab, stays in asked for clientQuery to
// refuse.
func (e exposed) listFor(ctx context.Context, asked url.Values) (exposed, url.Values, error) {
	list := e.resource.lensNamed(strings.TrimSpace(asked.Get("lens")))
	if list == nil || strings.TrimSpace(asked.Get("tab")) != "" {
		return e, asked, nil
	}
	if allowed, err := list.lens.visibleFor.Allows(ctx); err != nil || !allowed {
		return e, asked, err
	}
	e.resource = list
	left := maps.Clone(asked)
	left.Del("lens")

	return e, left, nil
}

// clientQuery checks what a program asks for against the list as the user sees it, where the pages' own drop what they
// don't know: a program learns what it asked for that the records don't have. A program reads what it asks for, with
// none of the tab, the group and the filters that the list opens with. It answers the query and whether the program
// asked for the summaries.
func (e exposed) clientQuery(ctx context.Context, list *bind.Table, asked url.Values) (schema.TableQuery, bool, error) {
	text := func(name string) string { return strings.TrimSpace(asked.Get(name)) }
	var invalid validation.Errors
	kept := url.Values{}
	tab, lens := text("tab"), text("lens")
	switch {
	case tab != "" && lens != "":
		invalid.Add("lens", "A list takes a `tab` or a `lens`, not both.")
	case lens != "":
		lenses, err := e.resource.lensesFor(ctx)
		if err != nil {
			return schema.TableQuery{}, false, err
		}
		invalid.Add("lens", fmt.Sprintf("These records have no lens `%s`.%s", lens, offered("lenses", namesOf(lenses, func(listed *resource) string { return listed.lens.name }))))
	case tab != "":
		if slices.ContainsFunc(list.Tabs, func(offered bind.Tab) bool { return offered.Name == tab }) {
			kept.Set("tab", tab)
		} else {
			invalid.Add("tab", fmt.Sprintf("These records' list has no tab `%s`.%s", tab, offered("tabs", namesOf(list.Tabs, func(tab bind.Tab) string { return tab.Name }))))
		}
	}
	// An empty group= and an empty filter[] stand for the list's default group and default filters.
	kept.Set("group", "")
	kept.Set("filter[]", "")
	if group := text("group"); group != "" {
		name := strings.TrimLeft(group, "-")
		if slices.ContainsFunc(list.Groups, func(offered bind.Group) bool { return offered.Name == name }) {
			kept.Set("group", group)
		} else {
			invalid.Add("group", fmt.Sprintf("These records can't be grouped by `%s`.%s", group, offered("groups", namesOf(list.Groups, func(group bind.Group) string { return group.Name }))))
		}
	}
	if search := text("search"); search != "" {
		if list.IsSearchable() {
			kept.Set("search", search)
		} else {
			invalid.Add("search", "These records can't be searched.")
		}
	}
	for _, key := range slices.Sorted(maps.Keys(asked)) {
		name, ok := filterName(key)
		if !ok {
			continue
		}
		if !slices.ContainsFunc(list.Filters, func(filter bind.Filter) bool { return filter.Name == name }) {
			invalid.Add("filters."+name, fmt.Sprintf("`%s` isn't a filter of these records.%s", name, offered("filters", namesOf(list.Filters, func(filter bind.Filter) string { return filter.Name }))))
			continue
		}
		for _, value := range asked[key] {
			if strings.TrimSpace(value) != "" {
				kept.Add(key, value)
			}
		}
	}
	unread, err := list.UnreadByProgram(ctx, kept.Encode())
	if err != nil {
		return schema.TableQuery{}, false, err
	}
	for _, field := range unread {
		if name, ok := strings.CutPrefix(field, "filters."); ok {
			invalid.Add(field, fmt.Sprintf("The filter `%s` doesn't take this value.%s", name, offeredValues(list, name)))
		}
	}
	if sort := text("sort"); sort != "" {
		for level := range strings.SplitSeq(sort, ",") {
			if name := strings.TrimLeft(strings.TrimSpace(level), "-"); !slices.Contains(list.Sortable, name) {
				invalid.Add("sort", fmt.Sprintf("These records can't be sorted by `%s`.%s", name, offered("sorts", list.Sortable)))
			}
		}
		kept.Set("sort", sort)
	}
	for _, name := range []string{"cursor", "page"} {
		if value := text(name); value != "" {
			kept.Set(name, value)
		}
	}
	if len(invalid) > 0 {
		return schema.TableQuery{}, false, &web.InputError{Fields: invalid}
	}
	query := bind.ParseQuery(kept.Encode(), list)
	if !kept.Has("tab") {
		query.Tab = nil
	}
	size, err := strconv.Atoi(text("per_page"))
	if err != nil || size <= 0 {
		size = list.PageSizes[0]
	}
	if size <= 0 {
		size = maxExposedPage
	}
	query.PerPage = new(int64(min(size, maxExposedPage)))
	summaries := text("summaries") == "true" || text("summaries") == "1"

	return query, summaries, nil
}

func namesOf[T any](offered []T, name func(T) string) []string {
	names := make([]string, len(offered))
	for i, one := range offered {
		names[i] = name(one)
	}

	return names
}

// offeredValues are the values of the filter that its refusal names, none for one that takes others.
func offeredValues(list *bind.Table, name string) string {
	index := slices.IndexFunc(list.Filters, func(filter bind.Filter) bool { return filter.Name == name })
	filter := list.Filters[index]
	values := filter.Choices
	if shown := slices.IndexFunc(list.Schema.Filters, func(filter schema.Filter) bool { return filter.Name == name }); shown >= 0 {
		switch list.Schema.Filters[shown].Component {
		case "TernaryFilter", "TrashedFilter":
			values = []string{"true", "false"}
		}
	}
	if len(values) == 0 || len(values) > mostOfferedValues || filter.Related != nil {
		return ""
	}

	return offered("values", values)
}

// filter[status] and filter[status][] name the filter status.
func filterName(key string) (string, bool) {
	rest, ok := strings.CutPrefix(key, "filter[")
	if !ok {
		return "", false
	}
	name, _, ok := strings.Cut(rest, "]")

	return name, ok && name != ""
}

// The largest size that the list offers within what the program asked for and the page's bound, or else its smallest.
func exposedPageSize(offered []int, asked string) int {
	sizes := slices.DeleteFunc(slices.Clone(offered), func(size int) bool { return size <= 0 })
	if len(sizes) == 0 {
		return maxExposedPage
	}
	wanted, err := strconv.Atoi(asked)
	if err != nil {
		wanted = sizes[0]
	}
	wanted = min(max(wanted, 1), maxExposedPage)
	fitting := slices.DeleteFunc(slices.Clone(sizes), func(size int) bool { return size > wanted })
	if len(fitting) == 0 {
		return slices.Min(sizes)
	}

	return slices.Max(fitting)
}

// exposedList is a page of the records as a program's query asks for it, before an interface shapes its rows.
type exposedList struct {
	// The list's paginator as it writes it, with the groups beside it for a grouped list and the summaries for a program
	// that asked.
	page  *schema.RecordPage
	query schema.TableQuery
	// Each row with the record that it shows, which a store's page may lack.
	rows    []schema.ResourceRecord
	records []any
}

// list reads a page of the list that the query names, through the table that within narrowed r to.
func (e exposed) list(r *web.Request) (*exposedList, error) {
	list, asked, err := e.listFor(r, r.URL.Query())
	if err != nil {
		return nil, err
	}
	seen, err := list.resource.tableFor(r)
	if err != nil {
		return nil, err
	}
	query, summaries, err := list.clientQuery(r, seen.list, asked)
	if err != nil {
		return nil, err
	}
	listing, err := list.resource.listRecords(r, query)
	if err != nil {
		return nil, err
	}
	listed := &exposedList{page: &schema.RecordPage{}, query: query, records: listing.Rows}
	if err := remarshal(listing.Records, &listed.page.Page); err != nil {
		return nil, err
	}
	if err := json.Unmarshal(listed.page.Page["data"], &listed.rows); err != nil {
		return nil, err
	}
	if err := list.showImages(r, seen.list.Images, listed); err != nil {
		return nil, err
	}
	if query.Group != nil {
		groups, err := list.resource.recordGroups(r, query, listing.Rows)
		if err != nil {
			return nil, err
		}
		if of, ok := groups.Value(); ok {
			listed.page.Groups = append([]schema.RecordGroup{}, of...)
		}
	}
	if summaries {
		ofPage, err := list.resource.pageSummaries(r, query, listing)
		if err != nil {
			return nil, err
		}
		all, err := list.resource.allSummaries(r, query)
		if err != nil {
			return nil, err
		}
		if all != nil || ofPage != nil {
			listed.page.Summaries = &schema.TableSummaries{All: summariesOrNull(all), Page: ofPage}
		}
	}

	return listed, nil
}

// showImages leaves the path of a private image out of each row whose record the user may not view, as the panel's list
// does. The API's rows have the address of each image, where a column of the record holds it.
func (e exposed) showImages(r *web.Request, images []bind.ImageColumn, listed *exposedList) error {
	if e.address == nil {
		images = slices.DeleteFunc(slices.Clone(images), func(image bind.ImageColumn) bool { return image.Storage.IsPublic() })
	}
	if len(images) == 0 {
		return nil
	}
	for i, row := range listed.rows {
		var record any
		if i < len(listed.records) {
			record = listed.records[i]
		}
		canView := sync.OnceValues(func() (bool, error) {
			if record == nil {
				return false, nil
			}
			return isAllowed(e.authorizeView(r, record))
		})
		for _, image := range images {
			value, ok := row[image.Name]
			if !ok {
				continue
			}
			if !image.Storage.IsPublic() {
				_, own := ownImage(e.resource, images, image.Name)
				viewed, err := canView()
				if err != nil {
					return err
				}
				if !viewed || e.address != nil && !own {
					row[image.Name] = jsontext.Value("null")
					continue
				}
			}
			if e.address == nil {
				continue
			}
			column := fileField{at: image.Name, storage: image.Storage}
			if err := json.Unmarshal(value, &column.value); err != nil {
				return err
			}
			var base string
			if record != nil {
				key, err := e.resource.routeKeyOf(record)
				if err != nil {
					return err
				}
				base = e.address(key)
			}
			shown, err := e.linked(r, record, column, base)
			if err != nil {
				return err
			}
			if row[image.Name], err = json.Marshal(shown); err != nil {
				return err
			}
		}
	}

	return nil
}

// page answers a page of the records as the list's paginator writes it.
func (e exposed) page(r *web.Request) (*schema.RecordPage, error) {
	r = e.within(r)
	listed, err := e.list(r)
	if err != nil {
		return nil, err
	}
	shown := listed.rows
	if e.exposure().Represent != nil {
		represented, err := e.representedRows(r, listed.records)
		if err != nil {
			return nil, err
		}
		represented = slices.DeleteFunc(represented, func(row schema.ResourceRecord) bool { return row == nil })
		shown = append(represented, shown[min(len(listed.records), len(shown)):]...)
	}
	for i, row := range shown {
		shown[i] = e.shaped(row)
	}
	listed.page.Page["data"], err = json.Marshal(shown)

	return listed.page, err
}

// representedRows is what the host builds from each of the listed records, nil for one that the user may list but not
// view.
func (e exposed) representedRows(r *web.Request, records []any) ([]schema.ResourceRecord, error) {
	rows := make([]schema.ResourceRecord, len(records))
	var viewed []any
	var places []int
	for i, record := range records {
		err := e.authorizeView(r, record)
		switch web.StatusOf(err) {
		case http.StatusForbidden, http.StatusNotFound:
			continue
		}
		if err != nil {
			return nil, err
		}
		viewed, places = append(viewed, record), append(places, i)
	}
	represented, err := e.represented(r, viewed, true)
	if err != nil {
		return nil, err
	}
	for i, place := range places {
		rows[place] = represented[i]
	}

	return rows, nil
}

func remarshal(value, into any) error {
	encoded, err := json.Marshal(value)
	if err != nil {
		return err
	}

	return json.Unmarshal(encoded, into)
}

// exposedRecord is a record as a program reads it, with the version that its edit page carries and the entity tag over
// it, which a resource without its version check has none of.
type exposedRecord struct {
	key        string
	attributes schema.ResourceRecord
	version    schema.StoredVersion
	etag       string
	record     any
	// The resource as the user sees it on the record, the zero value for a record that the host represents.
	shown schema.Resource
	// labels are those of the records that the fields of its form choose.
	labels schema.OptionLabels
}

// read answers the record as its View page shows it, or as the exposure's representation builds it.
func (e exposed) read(r *web.Request, key string) (exposedRecord, error) {
	r = e.within(r)
	record, err := e.resource.find(r, key)
	if err != nil {
		return exposedRecord{}, err
	}
	if err := e.authorizeView(r, record); err != nil {
		return exposedRecord{}, err
	}
	// What the record shows loads only the related records that the user reaches, and its version covers them all.
	version, err := e.resource.formVersion(r, record)
	if err != nil {
		return exposedRecord{}, err
	}
	var attributes schema.ResourceRecord
	var view schema.RecordView
	viewer := e.resource.filesFor(r, record, nil)
	if e.exposure().Represent != nil {
		var represented []schema.ResourceRecord
		if represented, err = e.represented(r, []any{record}, false); err == nil {
			attributes = represented[0]
		}
	} else if view, err = e.pages().recordViewOf(r.WithContext(e.readingPaths(r)), record, viewer); err == nil {
		attributes, err = e.uncomputed(r, record, view.Record)
	}
	if err != nil {
		return exposedRecord{}, err
	}
	routeKey, err := e.resource.routeKeyOf(record)
	if err != nil {
		return exposedRecord{}, err
	}
	attributes = e.shaped(attributes)
	if e.address != nil && e.exposure().Represent == nil {
		if err := e.linkFiles(r, record, attributes, viewer, e.address(routeKey)); err != nil {
			return exposedRecord{}, err
		}
	}
	var tag schema.RecordVersion
	if !e.resource.withoutVersionCheck {
		if tag, err = tagOf(routeKey, version); err != nil {
			return exposedRecord{}, err
		}
	}

	return exposedRecord{key: routeKey, attributes: attributes, version: version, etag: string(tag), record: record, shown: view.Resource, labels: view.OptionLabels}, nil
}

// readingPaths is the context on which a program reads the path of a private file, and where the answer gives addresses,
// that of every file, for linkFiles to replace.
func (e exposed) readingPaths(ctx context.Context) context.Context {
	if e.address != nil {
		return files.ReadingEveryPath(ctx)
	}

	return files.ReadingPaths(ctx)
}

// represented is what the host builds from each of records, which the user may view. It holds the record whole, so what
// the user may not see of the record in the panel is taken out of it. A listed record lacks the related records that find
// loads.
func (e exposed) represented(r *web.Request, records []any, listed bool) ([]schema.ResourceRecord, error) {
	represented := make([]schema.ResourceRecord, len(records))
	for i, record := range records {
		if err := remarshal(e.exposure().Represent(record), &represented[i]); err != nil {
			return nil, err
		}
	}
	var asked []bind.Entry
	if infolist := e.resource.resolved.entries.infolist; infolist != nil {
		asked = infolist.Entries
	}
	var lenses bind.Access
	for _, list := range e.resource.everyList() {
		expansion := list.resolved.list.Expansion
		switch {
		case expansion == nil:
		case list.lens == nil:
			asked = slices.Concat(asked, expansion.Entries)
		default:
			// Its VisibleFunc may read what the lens's query alone loads.
			lenses = lenses.Hiding(bind.Refusable(expansion.Entries))
		}
	}
	// The load below keeps the related records that the user reaches alone, which would hide one that the policy refuses.
	accesses := make([]bind.Access, len(records))
	for i, record := range records {
		access, err := e.resource.accessOn(r, programReader, record)
		if err != nil {
			return nil, err
		}
		accesses[i] = access.Hiding(lenses)
	}
	// The host's function reads the record as the list or the View page loaded it, so what a VisibleFunc reads loads
	// after it.
	lacking := make([]bool, len(records))
	if readRecord(asked) {
		var err error
		if lacking, err = e.resource.loadViewed(r, records, listed); err != nil {
			return nil, err
		}
	}
	refusable := bind.Refusable(asked)
	for i, record := range records {
		if lacking[i] {
			accesses[i].Hiding(refusable).Hide(represented[i])
			continue
		}
		whole, err := wire.Record(record)
		if err != nil {
			return nil, err
		}
		if err := bind.HideRefused(asked, record, whole, represented[i], false); err != nil {
			return nil, err
		}
		accesses[i].Hide(represented[i])
	}

	return represented, nil
}

// writeBody reads a write's body as the form's values: through the exposure's input, or as it is. A value that the
// write doesn't take is refused by its name, whether the body sent it or the input's function set it, so an input
// writes no field that the access leaves out or that the user may not write.
func (e exposed) writeBody(body jsontext.Value, takes map[string]any) (map[string]jsontext.Value, error) {
	var values map[string]jsontext.Value
	if input := e.exposure().Input; input != nil {
		filled, err := input(body, e.resource.inputFor)
		if err != nil {
			return nil, refusedBody(err)
		}
		values = make(map[string]jsontext.Value, len(filled))
		for name, value := range filled {
			if values[name], err = json.Marshal(value); err != nil {
				return nil, err
			}
		}
	} else if err := json.Unmarshal(body, &values); err != nil || values == nil {
		return nil, &web.InputError{Fields: validation.Errors{{Field: "", Messages: []string{"The body must be a JSON object."}}}}
	}
	var invalid validation.Errors
	for _, name := range slices.Sorted(maps.Keys(values)) {
		if _, ok := takes[name]; !ok {
			invalid.Add(name, fmt.Sprintf("`%s` isn't a field that this write takes.%s", name, offered("fields", slices.Sorted(maps.Keys(takes)))))
		}
	}
	if len(invalid) > 0 {
		return nil, &web.InputError{Fields: invalid}
	}

	return values, nil
}

// refusedBody names the member of a body that an input's type doesn't take, and leaves out the decoder's words, which
// name the application's types. Another error is the input's function's own.
func refusedBody(err error) error {
	if _, ok := errors.AsType[*jsontext.SyntacticError](err); ok {
		return &web.InputError{Fields: validation.Errors{{Field: "", Messages: []string{"The body isn't the input that this write takes."}}}}
	}
	semantic, ok := errors.AsType[*json.SemanticError](err)
	if !ok {
		return err
	}
	field := strings.Join(slices.Collect(semantic.JSONPointer.Tokens()), ".")
	message := fmt.Sprintf("`%s` isn't a value that this write takes.", field)
	switch {
	case field == "":
		message = "The body isn't the input that this write takes."
	case errors.Is(err, json.ErrUnknownName):
		message = fmt.Sprintf("`%s` isn't a field that this write takes.", field)
	}

	return &web.InputError{Fields: validation.Errors{{Field: field, Messages: []string{message}}}}
}

// A program's body is JSON, and an empty one is an empty object.
func requestJSON(r *web.Request) (jsontext.Value, error) {
	if r.Body == nil || r.Body == http.NoBody || r.ContentLength == 0 {
		return jsontext.Value("{}"), nil
	}
	body, err := r.JSON[jsontext.Value]()
	if err != nil || len(bytes.TrimSpace(body)) == 0 {
		return nil, &web.InputError{Fields: validation.Errors{{Field: "", Messages: []string{"The body must be JSON."}}}}
	}

	return body, nil
}

// listRequest is the request of the list's page whose query string is query, under the program's context and path values.
func listRequest(r *web.Request, query url.Values) *web.Request {
	request := r.Clone(r.Context())
	request.Method, request.Body, request.ContentLength = http.MethodGet, http.NoBody, 0
	request.URL.RawQuery = query.Encode()

	return builtRequest(request)
}

// uncreatable says why a program can't create a record.
func uncreatable(requires []string) string {
	return fmt.Sprintf("A record can't be created here: it requires %s, which only the panel's pages fill.", strings.Join(requires, ", "))
}

// create writes a record of body through the create page's path, and answers it. With check it stops once the input is
// valid, as errPrecognitionValid.
func (e exposed) create(r *web.Request, body jsontext.Value, check *validate.Precognition) (any, error) {
	r = e.within(r)
	takes, requires, err := e.writeSchema(r, schema.OperationCreate)
	if err != nil {
		return nil, err
	}
	if len(requires) > 0 {
		return nil, &web.InputError{Fields: validation.Errors{{Field: "", Messages: []string{uncreatable(requires)}}}}
	}
	values, err := e.writeBody(body, takes.properties)
	if err != nil {
		return nil, err
	}
	pg := e.pages()
	writes, err := pg.writes(r, nil, "")
	if err != nil {
		return nil, err
	}
	var record any
	err = pg.transaction(r, func(r *web.Request) error {
		record, err = writes.store(r, write{kind: writeProgram, values: values, check: check})
		return err
	})

	return record, err
}

// update saves the fields of body alone, as a section of the edit page saves, over version, which the save compares with
// the record that it locks unless it is empty. With check it stops once the input is valid, as errPrecognitionValid.
func (e exposed) update(r *web.Request, record any, body jsontext.Value, version string, check *validate.Precognition) error {
	r = e.within(r)
	takes, _, err := e.writeSchema(r, schema.OperationEdit)
	if err != nil {
		return err
	}
	values, err := e.writeBody(body, takes.properties)
	if err != nil {
		return err
	}
	if e.address != nil {
		key, err := e.resource.routeKeyOf(record)
		if err != nil {
			return err
		}
		if err := e.takeLinks(r, key, values, e.address(key)); err != nil {
			return err
		}
	}
	pg := e.pages()
	writes, err := pg.writes(r, record, schema.RecordAbilityUpdate)
	if err != nil {
		return err
	}

	return pg.transaction(r, func(r *web.Request) error {
		return writes.update(r, record, write{kind: writeProgram, values: values, version: version, check: check})
	})
}

// errStale is a write whose record changed since the version that the program read.
var errStale = errors.New("halogen: the record changed since its version was read")

// The built-in Delete, which the boot found where the access opens deletes.
func (e exposed) deleteAction() (*bind.Action, bool) {
	pg := e.pages()
	for _, place := range []actionPlace{placeRecord, placeEditHeader, placeViewHeader} {
		for _, action := range bind.Actions(pg.placed(place)) {
			if action.Builtin == bind.BuiltinDelete && action.Kind == bind.ActionRecord {
				return action, true
			}
		}
	}

	return nil, false
}

// readyDelete checks the delete of the record as its page checks it, and answers what runs it: the Delete action's write,
// on the record locked and compared with version unless it is empty.
func (e exposed) readyDelete(r *web.Request, record any, version string) (func() error, error) {
	pg := e.pages()
	if err := pg.refuseReadOnly(r, "delete", runRecord); err != nil {
		return nil, err
	}
	action, ok := e.deleteAction()
	if !ok {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	if err := pg.offers(r, action, record); err != nil {
		return nil, err
	}
	writes, err := pg.writes(r, record, schema.RecordAbilityDelete)
	if err != nil {
		return nil, err
	}
	locked := func(tx *web.Request) error {
		if version != "" {
			current, err := e.resource.lockRecord(tx, record)
			if err != nil {
				return err
			}
			held, err := e.resource.formVersion(tx, current)
			if err != nil {
				return err
			}
			if held.String() != version {
				return errStale
			}
			record = current
		}
		return pg.deleteLocked(tx, writes, action, record, "")
	}

	return func() error {
		// A store's record has no row to lock.
		if e.resource.isStored() {
			return locked(r)
		}
		return db.Transaction(r, func(ctx context.Context) error { return locked(r.WithContext(ctx)) })
	}, nil
}

func (e exposed) delete(r *web.Request, record any, version string) error {
	run, err := e.readyDelete(r, record, version)
	if err != nil {
		return err
	}

	return run()
}
