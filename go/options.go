package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"iter"
	"net/http"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

type optionsQuery struct {
	// Search is the text that the user typed, ?search=.
	Search string
	// Parents are the values of the fields that a select's options depend
	// on, in order: ?parent= for one, ?parent[]= for several.
	Parents []string
	// Record is the route key of the record being edited, ?record=, which a
	// select that ignores it leaves out.
	Record string
	// Values are the keys of the chosen options of a filter, ?values[]=,
	// whose labels the list wants before any search.
	Values []string
	// Related is the resource in the panel of the model whose records a
	// relationship's options are, whose scope the options keep to.
	Related *resource
	// Limit is how many options to find at most in place of the field's or
	// the filter's own limit, or 0 for that one.
	Limit int
}

func (r *resource) modelType() reflect.Type {
	return r.model.Type()
}

func (r *resource) holdsAll(ctx context.Context, keys []any) (bool, error) {
	count, err := r.scoped(ctx).WhereIn(r.resolved.keyColumn, keys).Count(ctx)

	return count == len(keys), err
}

func (p *panel) resourceOf(model reflect.Type) (*resource, bool) {
	for _, resource := range p.resources {
		if resource.modelType() == model {
			return resource, true
		}
	}

	return nil, false
}

func (p *panel) hasResourceOf(model reflect.Type) bool {
	_, ok := p.resourceOf(model)

	return ok
}

func narrowingProblems(inputs []bind.Input, user reflect.Type) []error {
	var problems []error
	for path, input := range bind.FieldsOf(inputs, "") {
		for _, input := range input.Selects() {
			if input.NarrowsFor != nil && input.NarrowsFor != user {
				problems = append(problems, input.Site.At(fmt.Errorf("its %s field's QueryFunc narrows the options for a *%s, but the panel's users are %s: write it over *%s", path, input.NarrowsFor.Name(), user.Name(), user.Name())))
			}
		}
	}

	return problems
}

func optionFields(inputs []bind.Input) iter.Seq2[string, bind.Input] {
	return func(yield func(string, bind.Input) bool) {
		for path, input := range bind.FieldsOf(inputs, "") {
			if input.Options != nil && !yield(path, input) {
				return
			}
		}
	}
}

// fieldAt returns the field at path on operation's page whose options the field-options endpoint serves: a select's, or an
// icon picker's.
func fieldAt(inputs []bind.Input, path string, operation schema.Operation) (bind.Input, bool) {
	serves := func(input bind.Input) bool { return input.Options != nil || input.Icons != nil }
	offers := func(input bind.Input) bool { return serves(input) || input.Items != nil }
	_, input, ok := bind.Find(inputs, path, offers, bind.ShownOn(operation))

	return input, ok && serves(input)
}

// operationOf returns the page whose field r asks about: the edit page when it names the record that the form edits, and
// the create page without one.
func operationOf(r *web.Request) schema.Operation {
	if strings.TrimSpace(r.URL.Query().Get("record")) == "" {
		return schema.OperationCreate
	}

	return schema.OperationEdit
}

func (r *resource) filterRelated(ctx context.Context, filter string) (reflect.Type, bool) {
	for _, bound := range r.listIn(ctx).Filters {
		if bound.Name == filter && bound.Options != nil {
			return bound.Related, true
		}
	}

	return nil, false
}

func (r *resource) filterOptions(ctx context.Context, filter string, query optionsQuery) ([]schema.SelectOption, error) {
	for _, bound := range r.listIn(ctx).Filters {
		if bound.Name != filter || bound.Options == nil {
			continue
		}
		if len(query.Values) > 0 {
			return bound.OptionLabels(ctx, boundQuery(ctx, query).Base, query.Values)
		}
		return bound.Options(ctx, boundQuery(ctx, query))
	}

	return nil, web.Errorf(http.StatusNotFound, "Not Found")
}

// filterLoader returns the function that reads the options of filter's OptionsFunc for a request, or nil.
func (r *resource) filterLoader(filter string) func(ctx context.Context) ([]schema.SelectOption, error) {
	for _, bound := range r.resolved.list.Filters {
		if bound.Name == filter {
			return bound.LoadOptions
		}
	}

	return nil
}

func (r *resource) loadsFilterOptions() bool {
	return slices.ContainsFunc(r.resolved.list.Filters, func(filter bind.Filter) bool { return filter.LoadOptions != nil })
}

func (r *resource) filterPreloads(filter string) bool {
	for _, bound := range r.resolved.list.Filters {
		if bound.Name == filter {
			return bound.Options != nil && bound.Preloads
		}
	}

	return false
}

// The labels of the choices that operation's page of record shows.
func (r *resource) optionLabels(ctx context.Context, operation schema.Operation, record any) (schema.OptionLabels, error) {
	access, err := r.accessOn(ctx, pageReader, record)
	if err != nil {
		return nil, err
	}
	attributes, err := r.editAttributes(ctx, record)
	if err != nil {
		return nil, err
	}
	access.Hide(attributes)

	return formLabels(ctx, recordInputs(r.resolved.inputs), operation, access, attributes)
}

// The create form starts on fill, from the URL, or else on each field's default.
func (r *resource) defaultLabels(ctx context.Context, fill map[string]jsontext.Value) (schema.OptionLabels, error) {
	access, err := r.fieldAccess(ctx)
	if err != nil {
		return nil, err
	}
	defaults, err := bind.ResolveDefaults(ctx, r.resolved.inputs)
	if err != nil {
		return nil, err
	}
	inputs := recordInputs(r.resolved.inputs)

	return formLabels(ctx, inputs, schema.OperationCreate, access, startingValues(inputs, schema.OperationCreate, access, fill, defaults))
}

// modalStart returns the computed defaults that the modal of an action, whose fields are inputs, starts with, and the
// labels of the choices that it starts with by any default.
func modalStart(ctx context.Context, inputs []bind.Input, access bind.Access) (map[string]jsontext.Value, schema.OptionLabels, error) {
	if ctx.Value(panelKey{}) == nil || ctx.Value(declaredKey{}) != nil {
		return nil, nil, nil
	}
	defaults, err := bind.ResolveDefaults(ctx, inputs)
	if err != nil {
		return nil, nil, err
	}
	labels, err := formLabels(ctx, inputs, schema.OperationCreate, access, startingValues(inputs, schema.OperationCreate, access, defaults))
	if err != nil || len(labels) == 0 {
		return defaults, nil, err
	}

	return defaults, labels, nil
}

// startingValues are what the form of inputs starts with on operation's page, short of what access hides: the first of
// computed to hold a field, or else its own default.
func startingValues(inputs []bind.Input, operation schema.Operation, access bind.Access, computed ...map[string]jsontext.Value) schema.ResourceRecord {
	start := schema.ResourceRecord{}
	for _, input := range bind.On(inputs, operation) {
		column := input.Field.Column
		if access.IsHidden(column) {
			continue
		}
		if len(input.Default) > 0 {
			start[column] = input.Default
		}
		for _, values := range slices.Backward(computed) {
			if value, ok := values[column]; ok {
				start[column] = value
			}
		}
	}

	return start
}

// heldChoices are the values of a form of inputs, and what each item that the user adds to one of its lists starts with,
// by the path of the list and, in a builder, of the block.
type heldChoices struct {
	inputs []bind.Input
	values schema.ResourceRecord
	added  map[string]schema.ResourceRecord
}

// The items that hold the field at path, or the form's own values for a field of no list.
func (h heldChoices) items(path string) []schema.ResourceRecord {
	items := itemsHolding(h.inputs, h.values, path)
	if at := strings.LastIndex(path, "."); at > 0 {
		if start, ok := h.added[path[:at]]; ok {
			items = append(items, start)
		}
	}

	return items
}

func (h heldChoices) add(operation schema.Operation, access bind.Access, defaults map[string]jsontext.Value) {
	for _, list := range h.inputs {
		// The one record of a layout that is there already starts nothing but the items of its own lists.
		isHeld := list.Items != nil && list.Items.One && h.values[list.Field.Column].Kind() == '{'
		h.addTo(list, operation, access, defaults, "", isHeld)
	}
}

func (h heldChoices) addTo(list bind.Input, operation schema.Operation, access bind.Access, defaults map[string]jsontext.Value, prefix string, isHeld bool) {
	column := list.Field.Column
	if list.Items == nil || access.IsHidden(column) {
		return
	}
	for _, kind := range list.Items.Kinds {
		path := prefix + column
		if kind.Block != "" {
			path += "." + kind.Block
		}
		access, defaults := access.Items(column, kind.Block), bind.ItemDefaults(defaults, column, kind.Block)
		if !isHeld {
			h.added[path] = startingValues(kind.Inputs, operation, access, defaults)
		}
		for _, nested := range kind.Inputs {
			h.addTo(nested, operation, access, defaults, path+".", false)
		}
	}
}

// Whether an item that the user adds to list starts with a choice that has a label, or an icon that has a drawing.
func addsChoices(list bind.Input) bool {
	if list.Items == nil {
		return false
	}
	for path, field := range bind.FieldsOf([]bind.Input{list}, "") {
		isStarted := len(field.Default) > 0 || field.DefaultFunc != nil
		if isStarted && strings.Contains(path, ".") && (field.Options != nil || field.Icons != nil) {
			return true
		}
	}

	return false
}

// formLabels names the choices that values, those by column of a form of inputs on operation's page, make, and those
// that an item that the user of access adds starts with.
func formLabels(ctx context.Context, inputs []bind.Input, operation schema.Operation, access bind.Access, values schema.ResourceRecord) (schema.OptionLabels, error) {
	inputs = bind.On(inputs, operation)
	held := heldChoices{inputs: inputs, values: values, added: map[string]schema.ResourceRecord{}}
	lists := slices.DeleteFunc(slices.Clone(inputs), func(input bind.Input) bool { return !addsChoices(input) })
	if operation != schema.OperationView && len(lists) > 0 {
		defaults, err := bind.ResolveDefaults(ctx, lists)
		if err != nil {
			return nil, err
		}
		held.add(operation, access, defaults)
	}
	labels, err := itemOptionLabels(ctx, held)
	if err != nil {
		return nil, err
	}
	for _, input := range inputs {
		if input.Morph != nil {
			input = input.OfMorph(keyOf(values[input.Morph.Kind.Column]))
		}
		label, ok, err := chosenLabel(ctx, input, values[input.Field.Column])
		if err != nil {
			return nil, err
		}
		if ok {
			labels[input.Field.Column] = label
		}
	}
	for path, input := range bind.FieldsOf(inputs, "") {
		if input.Icons == nil {
			continue
		}
		var chosen []schema.Icon
		for _, icon := range keysAt(held.items(path), path) {
			chosen = append(chosen, schema.Icon(icon))
		}
		if drawings := icons.Named(chosen...); drawings != nil {
			labels[path] = schema.OptionLabel{IconNodes: drawings}
		}
	}

	return labels, nil
}

// optionsOf returns the options of keys, the values that input's select chose. A relationship's are of the records
// that the user on ctx may list, in its resource's scope and the field's own query, and no other key gets one.
func optionsOf(ctx context.Context, input bind.Input, keys []string) ([]schema.SelectOption, error) {
	// A tag is its own label.
	if input.OptionLabels == nil || input.Tags != nil || len(keys) == 0 {
		return nil, nil
	}
	if input.Related == nil {
		return input.OptionLabels(ctx, nil, keys)
	}
	panel, ok := ctx.Value(panelKey{}).(*panel)
	if !ok {
		return nil, nil
	}
	related, ok := panel.resourceOf(input.Related)
	if !ok {
		return nil, nil
	}
	allowed, err := isAllowed(related.authorizeViewAny(ctx))
	if err != nil || !allowed {
		return nil, err
	}

	return input.OptionLabels(ctx, related.scoped(ctx), keys)
}

// False when the select labels none of the values that raw, its field's JSON, holds.
func chosenLabel(ctx context.Context, input bind.Input, raw jsontext.Value) (schema.OptionLabel, bool, error) {
	var value any
	if len(raw) == 0 || json.Unmarshal(raw, &value) != nil {
		return schema.OptionLabel{}, false, nil
	}
	values := validate.OptionValues(value)
	if len(values) == 0 {
		return schema.OptionLabel{}, false, nil
	}
	found, err := optionsOf(ctx, input, values)
	if err != nil || len(found) == 0 {
		return schema.OptionLabel{}, false, err
	}
	if _, list := value.([]any); list {
		return schema.OptionLabel{Options: found}, true, nil
	}

	return schema.OptionLabel{Label: found[0].Label}, true, nil
}

func itemOptionLabels(ctx context.Context, held heldChoices) (schema.OptionLabels, error) {
	labels := schema.OptionLabels{}
	for path, input := range optionFields(held.inputs) {
		if !strings.Contains(path, ".") {
			continue
		}
		var found []schema.SelectOption
		var err error
		if input.Morph != nil {
			found, err = itemMorphOptions(ctx, input, held.items(path))
		} else {
			found, err = optionsOf(ctx, input, keysAt(held.items(path), path))
		}
		if err != nil {
			return nil, err
		}
		if len(found) > 0 {
			labels[path] = schema.OptionLabel{Options: found}
		}
	}

	return labels, nil
}

// Records of two types may share a key, so each option names its type as its parent, the types in order.
func itemMorphOptions(ctx context.Context, input bind.Input, items []schema.ResourceRecord) ([]schema.SelectOption, error) {
	var kinds []string
	keys := map[string][]string{}
	for _, item := range items {
		kind, key := keyOf(item[input.Morph.Kind.Column]), keyOf(item[input.Field.Column])
		if kind == "" || key == "" || slices.Contains(keys[kind], key) {
			continue
		}
		if _, ok := keys[kind]; !ok {
			kinds = append(kinds, kind)
		}
		keys[kind] = append(keys[kind], key)
	}
	slices.Sort(kinds)
	var found []schema.SelectOption
	for _, kind := range kinds {
		of := input.OfMorph(kind)
		if of.Morph != nil {
			continue
		}
		options, err := optionsOf(ctx, of, keys[kind])
		if err != nil {
			return nil, err
		}
		for _, option := range options {
			option.Parent = new(kind)
			found = append(found, option)
		}
	}

	return found, nil
}

func itemOptionValues(inputs []bind.Input, record schema.ResourceRecord, path string) []string {
	return keysAt(itemsHolding(inputs, record, path), path)
}

// The keys that the field at path chooses in items, those that hold it, each once.
func keysAt(items []schema.ResourceRecord, path string) []string {
	column := path[strings.LastIndex(path, ".")+1:]
	var keys []string
	for _, item := range items {
		if raw := item[column]; len(raw) > 0 {
			if key := keyOf(raw); key != "" && !slices.Contains(keys, key) {
				keys = append(keys, key)
			}
		}
	}

	return keys
}

// The items of record's lists that hold the field at path, such as sections.story.post_id.
func itemsHolding(inputs []bind.Input, record schema.ResourceRecord, path string) []schema.ResourceRecord {
	column, rest, nested := strings.Cut(path, ".")
	if !nested {
		return []schema.ResourceRecord{record}
	}
	raw := record[column]
	list, ok := upload.InputAt(inputs, column, schema.OperationEdit)
	if !ok || list.Items == nil {
		return nil
	}
	var block string
	if list.Items.Blocks {
		block, rest, _ = strings.Cut(rest, ".")
	}
	kind, ok := list.Items.Kind(block)
	items := make([]schema.ResourceRecord, 1)
	var into any = &items
	if list.Items.One {
		into = &items[0]
	}
	if !ok || json.Unmarshal(raw, into) != nil {
		return nil
	}
	var held []schema.ResourceRecord
	for _, item := range items {
		if block != "" {
			var data schema.ResourceRecord
			if keyOf(item["type"]) != block || json.Unmarshal(item["data"], &data) != nil {
				continue
			}
			item = data
		}
		held = append(held, itemsHolding(kind.Inputs, item, rest)...)
	}

	return held
}

func boundQuery(ctx context.Context, query optionsQuery) bind.OptionsQuery {
	bound := bind.OptionsQuery{Search: query.Search, Parents: query.Parents, Record: query.Record, Limit: query.Limit}
	if query.Related != nil {
		bound.Base, bound.Trigrams = query.Related.scoped(ctx), query.Related.resolved.list.Trigrams()
	}

	return bound
}

// offered returns what a list's cell or board asks of r's records as its options.
func (r *resource) offered(ctx context.Context, search string) bind.OptionsQuery {
	return bind.OptionsQuery{Search: search, Base: r.scoped(ctx), Trigrams: r.resolved.list.Trigrams()}
}

// A locked select is a 403: the page's option labels already show its choice, and nothing is searched.
func (pg *resourcePages) fieldOptions(r *web.Request) *web.Response {
	field := r.PathValue("field")
	if input, ok := pg.resource.recordOptionsField(field, operationOf(r)); ok {
		return pg.relatedOptions(r, input)
	}
	input, ok := fieldAt(pg.resource.resolved.inputs, field, operationOf(r))
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	access, err := pg.resource.fieldAccess(r)
	if err != nil {
		return web.Fail(err)
	}
	owner, _, nested := strings.Cut(field, ".")
	hidden, locked := access.At(field)
	// A read-only select shows its choice from the page's option labels and
	// never searches.
	searches := input.Related != nil || input.Morph != nil || input.SearchResults || input.Icons != nil || input.RelatedValue != nil
	neverWritten := !input.Writes(schema.OperationCreate) && !input.Writes(schema.OperationEdit)
	if hidden || searches && (locked || neverWritten) || nested && access.IsLocked(owner) {
		return web.Abort(http.StatusForbidden)
	}
	query := optionsQueryOf(r)
	if input = searchedIn(input, query); input.Related != nil {
		resource, err := pg.related(r, input.Related)
		if err != nil {
			return web.Fail(err)
		}
		query.Related = resource
	} else {
		canList, err := isAllowed(pg.resource.authorizeViewAny(r))
		if err != nil {
			return web.Fail(err)
		}
		canCreate, err := isAllowed(pg.resource.authorizeCreate(r))
		if err != nil {
			return web.Fail(err)
		}
		if !canList && !canCreate {
			return web.Abort(http.StatusForbidden)
		}
		// A field that searches names the values that it holds outside the page it searched.
		if len(query.Values) > 0 && input.Morph == nil && input.OptionLabels != nil {
			labelled, err := input.OptionLabels(r, nil, query.Values)
			if err != nil {
				return web.Fail(err)
			}

			return web.JSON(nonNil(labelled))
		}
	}
	if input.Icons != nil {
		return pg.panel.iconOptions(r, input.Icons)
	}

	return foundOptions(r, input, query)
}

func (r *resource) recordOptionsField(field string, operation schema.Operation) (bind.Input, bool) {
	offers := func(input bind.Input) bool { return input.RecordOptions != nil }
	input, ok := bind.InputAt(r.resolved.inputs, field, offers, bind.ShownOn(operation))

	return input, ok && offers(input)
}

// relatedOptions answers the options of a related value's checkbox list for the record that ?record= names, which the
// user may open, or for a new record without it. A read-only list shows them too.
func (pg *resourcePages) relatedOptions(r *web.Request, input bind.Input) *web.Response {
	access, err := pg.resource.fieldAccess(r)
	if err != nil {
		return web.Fail(err)
	}
	if access.IsHidden(input.Field.Column) {
		return web.Abort(http.StatusForbidden)
	}
	var record any
	if key := optionsQueryOf(r).Record; key != "" {
		if record, err = pg.resource.find(r, key); err != nil {
			return web.Fail(err)
		}
		if err := pg.resource.authorize(r, schema.RecordAbilityView, record); err != nil {
			if err := pg.resource.authorize(r, schema.RecordAbilityUpdate, record); err != nil {
				return web.Fail(err)
			}
		}
	} else {
		canList, err := isAllowed(pg.resource.authorizeViewAny(r))
		if err != nil {
			return web.Fail(err)
		}
		canCreate, err := isAllowed(pg.resource.authorizeCreate(r))
		if err != nil {
			return web.Fail(err)
		}
		if !canList && !canCreate {
			return web.Abort(http.StatusForbidden)
		}
	}
	options, err := input.RecordOptions(r, record)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(options)
}

// searchedIn returns the key of a polymorphic relationship as a select of the
// records of the type that query's parent names, and any other input as it is.
func searchedIn(input bind.Input, query optionsQuery) bind.Input {
	if len(query.Parents) == 0 {
		return input
	}

	return input.OfMorph(query.Parents[0])
}

// formOptions answers for a select of a form that belongs to no resource: a dashboard's filters or an action's modal.
func (p *panel) formOptions(r *web.Request, inputs []bind.Input) *web.Response {
	access, err := bind.ResolveAccess(r, inputs)
	if err != nil {
		return web.Fail(err)
	}
	field := r.PathValue("field")
	owner, _, _ := strings.Cut(field, ".")
	input, ok := fieldAt(inputs, field, schema.OperationCreate)
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	if access.IsHidden(owner) || access.IsLocked(owner) {
		return web.Abort(http.StatusForbidden)
	}

	return p.inputOptions(r, input)
}

func (p *panel) iconOptions(r *web.Request, offers *bind.Icons) *web.Response {
	offered := offers.Only
	if len(offered) == 0 {
		var sets []string
		for _, set := range p.look.iconSets {
			sets = append(sets, set.id)
		}
		offered = icons.Offered(sets)
	}
	page, _ := strconv.Atoi(r.URL.Query().Get("page"))

	return web.JSON(icons.Options(offered, r.URL.Query().Get("search"), page))
}

func (p *panel) inputOptions(r *web.Request, input bind.Input) *web.Response {
	if input.Icons != nil {
		return p.iconOptions(r, input.Icons)
	}
	query := optionsQueryOf(r)
	if input = searchedIn(input, query); input.Related != nil {
		related, err := (&resourcePages{panel: p}).related(r, input.Related)
		if err != nil {
			return web.Fail(err)
		}
		query.Related = related
	}

	return foundOptions(r, input, query)
}

// foundOptions answers the options that query finds: a page of a relationship's records with their total for ?page=,
// and a list otherwise.
func foundOptions(r *web.Request, input bind.Input, query optionsQuery) *web.Response {
	if input.OptionsPage != nil && r.URL.Query().Has("page") {
		page, err := input.OptionsPage(r, boundQuery(r, query), r.Page(optionsLimit))
		if err != nil {
			return web.Fail(err)
		}

		return web.JSON(page)
	}
	found, err := input.Options(r, boundQuery(r, query))
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(nonNil(found))
}

func (pg *resourcePages) filterOptions(r *web.Request) *web.Response {
	if err := pg.resource.authorizeViewAny(r); err != nil {
		return web.Fail(err)
	}
	seen, err := pg.resource.tableFor(r)
	if err != nil {
		return web.Fail(err)
	}
	filter := r.PathValue("filter")
	related, ok := pg.resource.filterRelated(r, filter)
	if !ok || !slices.ContainsFunc(seen.list.Filters, func(shown bind.Filter) bool { return shown.Name == filter }) {
		return web.Abort(http.StatusNotFound)
	}
	query := optionsQueryOf(r)
	// A filter whose own function finds its options chooses no related record.
	if related != nil {
		if query.Related, err = pg.related(r, related); err != nil {
			return web.Fail(err)
		}
	}
	found, err := pg.resource.filterOptions(r, filter, query)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(nonNil(found))
}

// filterFieldOptions answers for a select of a filter's form as a dashboard's filters do.
func (pg *resourcePages) filterFieldOptions(r *web.Request) *web.Response {
	if err := pg.resource.authorizeViewAny(r); err != nil {
		return web.Fail(err)
	}
	seen, err := pg.resource.tableFor(r)
	if err != nil {
		return web.Fail(err)
	}
	for _, filter := range seen.list.Filters {
		if filter.Name == r.PathValue("filter") && filter.FormValues != nil {
			return pg.panel.formOptions(r, filter.Inputs)
		}
	}

	return web.Abort(http.StatusNotFound)
}

// related is the resource of model, whose records a select or a filter offers. The user may list them, and the tenant
// has the subscription that they need, whatever the resource that offers them needs.
func (pg *resourcePages) related(r *web.Request, model reflect.Type) (*resource, error) {
	resource, ok := pg.panel.resourceOf(model)
	if !ok {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}
	allowed, err := isAllowed(resource.authorizeViewAny(r))
	if err != nil {
		return nil, err
	}
	if !allowed {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}
	if err := pg.panel.refusesReached(r, resource); err != nil {
		return nil, err
	}

	return resource, nil
}

func optionsQueryOf(r *web.Request) optionsQuery {
	values := r.URL.Query()
	query := optionsQuery{
		Search: bind.AskedText(values.Get("search")),
		Record: bind.AskedText(values.Get("record")),
	}
	if parents := values["parent[]"]; len(parents) > 0 {
		for _, parent := range parents {
			query.Parents = append(query.Parents, bind.AskedText(parent))
		}
	} else if parent := bind.AskedText(values.Get("parent")); parent != "" {
		query.Parents = []string{parent}
	}
	for _, value := range values["values[]"] {
		if value = bind.AskedText(value); value != "" && len(query.Values) < optionsLimit {
			query.Values = append(query.Values, value)
		}
	}

	return query
}

const optionsLimit = 50

// The browser reads an empty list as no options, and null as none loaded.
func nonNil(options []schema.SelectOption) []schema.SelectOption {
	if options == nil {
		return []schema.SelectOption{}
	}

	return options
}
