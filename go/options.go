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
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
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
	count, err := r.scoped(ctx).WhereIn(r.keyColumn, keys).Count(ctx)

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
				problems = append(problems, fmt.Errorf("its %s field's QueryFunc narrows the options for a *%s, but the panel's users are %s: write it over *%s", path, input.NarrowsFor.Name(), user.Name(), user.Name()))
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

func (r *resource) optionField(field string) (bind.Input, bool) {
	for path, input := range optionFields(r.inputs) {
		if path == field {
			return input, true
		}
	}

	return bind.Input{}, false
}

func (r *resource) filterRelated(filter string) (reflect.Type, bool) {
	for _, bound := range r.list.Filters {
		if bound.Name == filter && bound.Options != nil {
			return bound.Related, true
		}
	}

	return nil, false
}

func (r *resource) filterOptions(ctx context.Context, filter string, query optionsQuery) ([]schema.SelectOption, error) {
	for _, bound := range r.list.Filters {
		if bound.Name != filter || bound.Options == nil {
			continue
		}
		if len(query.Values) > 0 {
			return bound.OptionLabels(ctx, query.Values)
		}
		return bound.Options(ctx, boundQuery(ctx, query))
	}

	return nil, web.Errorf(http.StatusNotFound, "Not Found")
}

func (r *resource) filterPreloads(filter string) bool {
	for _, bound := range r.list.Filters {
		if bound.Name == filter {
			return bound.Options != nil && bound.Preloads
		}
	}

	return false
}

func (r *resource) optionLabels(ctx context.Context, record any) (schema.OptionLabels, error) {
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return nil, err
	}
	if access, err = r.onRecord(ctx, access, record); err != nil {
		return nil, err
	}
	labels, err := itemOptionLabels(ctx, r.inputs, func() (schema.ResourceRecord, error) {
		attributes, err := r.editAttributes(record)
		access.Hide(attributes)
		return attributes, err
	})
	if err != nil {
		return nil, err
	}
	fields := reflect.ValueOf(record).Elem()
	for _, input := range recordInputs(r.inputs) {
		if morph := input.Morph; morph != nil {
			input = input.OfMorph(keyText(fields.FieldByIndex(morph.Kind.Index)))
		}
		if input.OptionLabels == nil || input.Related == nil && !input.SearchResults || access.IsHidden(input.Field.Column) {
			continue
		}
		if _, ok := labels[input.Field.Column]; ok {
			continue
		}
		if input.SearchResults {
			attributes, err := r.editAttributes(record)
			if err != nil {
				return nil, err
			}
			label, ok, err := chosenLabel(ctx, input, attributes[input.Field.Column])
			if err != nil {
				return nil, err
			}
			if ok {
				labels[input.Field.Column] = label
			}
			continue
		}
		if input.Link != nil {
			attributes, err := r.editAttributes(record)
			if err != nil {
				return nil, err
			}
			var keys []string
			if err := json.Unmarshal(attributes[input.Field.Column], &keys); err != nil {
				return nil, err
			}
			found, err := input.OptionLabels(ctx, keys)
			if err != nil {
				return nil, err
			}
			labels[input.Field.Column] = schema.OptionLabel{Options: nonNil(found)}
			continue
		}
		value := fields.FieldByIndex(input.Field.Index)
		if value.Kind() == reflect.Pointer {
			if value.IsNil() {
				continue
			}
			value = value.Elem()
		}
		found, err := input.OptionLabels(ctx, []string{fmt.Sprint(value.Interface())})
		if err != nil {
			return nil, err
		}
		if len(found) > 0 {
			labels[input.Field.Column] = schema.OptionLabel{Label: found[0].Label}
		}
	}

	return labels, nil
}

// The create form starts on fill, from the URL, or else on each field's default. Anyone can write the URL, so a record
// that a relationship doesn't offer the user gets no label.
func (r *resource) defaultLabels(ctx context.Context, fill map[string]jsontext.Value) (schema.OptionLabels, error) {
	panel, ok := ctx.Value(panelKey{}).(*panel)
	if !ok {
		return schema.OptionLabels{}, nil
	}
	access, err := r.fieldAccess(ctx)
	if err != nil {
		return nil, err
	}
	defaults, err := bind.ResolveDefaults(ctx, r.inputs)
	if err != nil {
		return nil, err
	}
	start := schema.ResourceRecord{}
	for _, input := range recordInputs(r.inputs) {
		column := input.Field.Column
		if access.IsHidden(column) || slices.Contains(input.HiddenOn, schema.OperationCreate) {
			continue
		}
		if value, ok := fill[column]; ok {
			start[column] = value
		} else if value, ok := defaults[column]; ok {
			start[column] = value
		} else if len(input.Default) > 0 {
			start[column] = input.Default
		}
	}

	return startLabels(ctx, panel, recordInputs(r.inputs), start)
}

// startLabels names the choices that start, the values that a form of inputs starts on, makes.
func startLabels(ctx context.Context, panel *panel, inputs []bind.Input, start schema.ResourceRecord) (schema.OptionLabels, error) {
	labels, err := itemOptionLabels(ctx, inputs, func() (schema.ResourceRecord, error) { return start, nil })
	if err != nil {
		return nil, err
	}
	for _, input := range inputs {
		if input.Morph != nil {
			input = input.OfMorph(keyOf(start[input.Morph.Kind.Column]))
		}
		var chosen any
		value, ok := start[input.Field.Column]
		if !ok || input.OptionLabels == nil || input.Related == nil && !input.SearchResults || json.Unmarshal(value, &chosen) != nil {
			continue
		}
		keys := validate.OptionValues(chosen)
		if input.Related != nil {
			if keys, err = offeredKeys(ctx, panel, input, keys); err != nil {
				return nil, err
			}
		}
		if len(keys) == 0 {
			continue
		}
		found, err := input.OptionLabels(ctx, keys)
		if err != nil {
			return nil, err
		}
		if len(found) == 0 {
			continue
		}
		if _, list := chosen.([]any); list {
			labels[input.Field.Column] = schema.OptionLabel{Options: found}
		} else {
			labels[input.Field.Column] = schema.OptionLabel{Label: found[0].Label}
		}
	}

	return labels, nil
}

// offeredKeys returns those of keys whose records input's relationship
// offers the user on ctx: in its resource's scope, which the user may list,
// and kept by the field's own query.
func offeredKeys(ctx context.Context, p *panel, input bind.Input, keys []string) ([]string, error) {
	related, ok := p.resourceOf(input.Related)
	if !ok {
		return nil, nil
	}
	var offered []string
	for _, key := range keys {
		if slices.Contains(offered, key) {
			continue
		}
		reached, err := reaches(ctx, related, input.Holds, []any{key})
		if err != nil {
			return nil, err
		}
		if reached {
			offered = append(offered, key)
		}
	}

	return offered, nil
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
	found, err := input.OptionLabels(ctx, values)
	if err != nil || len(found) == 0 {
		return schema.OptionLabel{}, false, err
	}
	if _, list := value.([]any); list {
		return schema.OptionLabel{Options: found}, true, nil
	}

	return schema.OptionLabel{Label: found[0].Label}, true, nil
}

func itemOptionLabels(ctx context.Context, inputs []bind.Input, read func() (schema.ResourceRecord, error)) (schema.OptionLabels, error) {
	labels := schema.OptionLabels{}
	panel, ok := ctx.Value(panelKey{}).(*panel)
	if !ok {
		return labels, nil
	}
	var attributes schema.ResourceRecord
	var err error
	for path, input := range optionFields(inputs) {
		if input.Related == nil && !input.SearchResults || !strings.Contains(path, ".") {
			continue
		}
		if attributes == nil {
			if attributes, err = read(); err != nil {
				return nil, err
			}
		}
		keys := itemOptionValues(inputs, attributes, path)
		if len(keys) == 0 {
			continue
		}
		if input.SearchResults {
			found, err := input.OptionLabels(ctx, keys)
			if err != nil {
				return nil, err
			}
			if len(found) > 0 {
				labels[path] = schema.OptionLabel{Options: found}
			}
			continue
		}
		related, ok := panel.resourceOf(input.Related)
		if !ok {
			continue
		}
		allowed, err := isAllowed(related.authorizeViewAny(ctx))
		if err != nil {
			return nil, err
		}
		if !allowed {
			continue
		}
		found, err := input.Options(ctx, bind.OptionsQuery{Base: related.scoped(ctx).WhereIn(related.keyColumn, keys), Limit: len(keys)})
		if err != nil {
			return nil, err
		}
		labels[path] = schema.OptionLabel{Options: nonNil(found)}
	}

	return labels, nil
}

func itemOptionValues(inputs []bind.Input, record schema.ResourceRecord, path string) []string {
	column, rest, nested := strings.Cut(path, ".")
	raw := record[column]
	if !nested {
		if key := keyOf(raw); len(raw) > 0 && key != "" {
			return []string{key}
		}
		return nil
	}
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
	var keys []string
	for _, item := range items {
		if block != "" {
			var data schema.ResourceRecord
			if keyOf(item["type"]) != block || json.Unmarshal(item["data"], &data) != nil {
				continue
			}
			item = data
		}
		keys = append(keys, itemOptionValues(kind.Inputs, item, rest)...)
	}

	return keys
}

func boundQuery(ctx context.Context, query optionsQuery) bind.OptionsQuery {
	bound := bind.OptionsQuery{Search: query.Search, Parents: query.Parents, Record: query.Record, Limit: query.Limit}
	if query.Related != nil {
		bound.Base = query.Related.scoped(ctx)
	}

	return bound
}

// A locked select is a 403: the page's option labels already show its choice, and nothing is searched.
func (pg *resourcePages) fieldOptions(r *web.Request) *web.Response {
	field := r.PathValue("field")
	input, ok := pg.resource.optionField(field)
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	access, err := pg.resource.fieldAccess(r)
	if err != nil {
		return web.Fail(err)
	}
	owner, _, nested := strings.Cut(field, ".")
	// A read-only select shows its choice from the page's option labels and
	// never searches.
	searches := input.Related != nil || input.Morph != nil || input.SearchResults
	if access.IsHidden(owner) || (nested || searches) && access.IsLocked(owner) {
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
	}
	found, err := input.Options(r, boundQuery(r, query))
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(nonNil(found))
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
	for path, input := range optionFields(inputs) {
		if path != field {
			continue
		}
		if access.IsHidden(owner) || access.IsLocked(owner) {
			return web.Abort(http.StatusForbidden)
		}
		return p.selectOptions(r, input)
	}

	return web.Abort(http.StatusNotFound)
}

func (p *panel) selectOptions(r *web.Request, input bind.Input) *web.Response {
	query := optionsQueryOf(r)
	if input = searchedIn(input, query); input.Related != nil {
		related, err := (&resourcePages{panel: p}).related(r, input.Related)
		if err != nil {
			return web.Fail(err)
		}
		query.Related = related
	}
	options, err := input.Options(r, boundQuery(r, query))
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(nonNil(options))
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
	related, ok := pg.resource.filterRelated(filter)
	if !ok || !slices.ContainsFunc(seen.list.Filters, func(shown bind.Filter) bool { return shown.Name == filter }) {
		return web.Abort(http.StatusNotFound)
	}
	query := optionsQueryOf(r)
	resource, err := pg.related(r, related)
	if err != nil {
		return web.Fail(err)
	}
	query.Related = resource
	found, err := pg.resource.filterOptions(r, filter, query)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(nonNil(found))
}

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

	return resource, nil
}

func optionsQueryOf(r *web.Request) optionsQuery {
	values := r.URL.Query()
	query := optionsQuery{
		Search: strings.TrimSpace(values.Get("search")),
		Record: strings.TrimSpace(values.Get("record")),
	}
	if parents := values["parent[]"]; len(parents) > 0 {
		query.Parents = parents
	} else if parent := strings.TrimSpace(values.Get("parent")); parent != "" {
		query.Parents = []string{parent}
	}
	for _, value := range values["values[]"] {
		if value = strings.TrimSpace(value); value != "" && len(query.Values) < optionsLimit {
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
