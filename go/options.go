package halogen

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"iter"
	"net/http"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/db"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

// OptionsQuery is what the options endpoints ask of a select's or a
// filter's options.
type OptionsQuery struct {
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
	Related AnyResource
	// Limit is how many options to find at most in place of the field's or
	// the filter's own limit, or 0 for that one.
	Limit int
}

// ResourceOptions is how a resource finds the options of its form's selects
// and its table's filters that load them from the server, as the user types
// or as other fields change, and the labels of the options that a record
// holds, which its edit page preloads.
type ResourceOptions interface {
	// FieldRelated returns the model whose records the form's select field
	// chooses, nil for a select whose options depend on other fields', and
	// false when the form has no field that loads its options under field.
	FieldRelated(field string) (reflect.Type, bool)
	// FieldOptions returns the options of the select field for query.
	FieldOptions(ctx context.Context, field string, query OptionsQuery) ([]schema.SelectOption, error)
	// FieldSearches reports whether the select field's options are what the
	// server finds as the user types, of no relationship.
	FieldSearches(field string) bool
	// FilterRelated returns the model whose records the table's filter
	// chooses, and false when the table has no filter that loads its
	// options under filter.
	FilterRelated(filter string) (reflect.Type, bool)
	// FilterOptions returns the options of the filter for query: those
	// of its values, or else those that its search finds.
	FilterOptions(ctx context.Context, filter string, query OptionsQuery) ([]schema.SelectOption, error)
	// FilterPreloads reports whether the list page sends the relationship
	// filter's first options: one that isn't searchable, or that preloads
	// them.
	FilterPreloads(filter string) bool
	// OptionLabels returns the labels of the records that record's
	// relationship fields have chosen, by field.
	OptionLabels(ctx context.Context, record any) (schema.OptionLabels, error)
}

// scopedResource is a resource over a model whose scope another resource's
// relationship options, and the records that its writes choose, keep to.
type scopedResource interface {
	AnyResource
	modelType() reflect.Type
	scopedQuery(ctx context.Context) any
	scopedChoices(ctx context.Context, keys []string) any
	// holdsAll reports whether the user may reach each record of keys, which
	// are distinct.
	holdsAll(ctx context.Context, keys []any) (bool, error)
	// keysByTitle returns the key column's value of the first record that
	// the user may reach whose title column holds value.
	keysByTitle(ctx context.Context, title, key, value string) ([]any, error)
	// reached reports for each of records, which a relationship loaded,
	// whether the user may reach it.
	reached(ctx context.Context, records []any) ([]bool, error)
	// scopedRows returns the rows of the records that the user may reach,
	// outside the trash, of the model's scope method named scope, if any,
	// and their key column.
	scopedRows(ctx context.Context, scope string) (*db.Query, string)
}

// modelType returns the resource's model.
func (r *Resource[M, U]) modelType() reflect.Type {
	return reflect.TypeFor[M]()
}

// scopedQuery returns the query of the records that the user may reach in
// ctx's request, a *model.Builder[M].
func (r *Resource[M, U]) scopedQuery(ctx context.Context) any {
	return r.scoped(ctx)
}

func (r *Resource[M, U]) scopedChoices(ctx context.Context, keys []string) any {
	return r.scoped(ctx).WhereIn(r.keyColumn, keys)
}

// holdsAll reports whether the user may reach each record of keys, which
// are distinct, in ctx's request.
func (r *Resource[M, U]) holdsAll(ctx context.Context, keys []any) (bool, error) {
	count, err := r.scoped(ctx).WhereIn(r.keyColumn, keys).Count(ctx)

	return count == len(keys), err
}

// resourceOf returns the panel's resource of model, whose scope the options
// of a relationship to model keep to, the first if the panel has several.
func (p *Panel[U]) resourceOf(model reflect.Type) (scopedResource, bool) {
	for _, resource := range p.resources {
		if scoped, ok := resource.(scopedResource); ok && scoped.modelType() == model {
			return scoped, true
		}
	}

	return nil, false
}

// optionFields yields selects by their paths, including those in list items.
func optionFields(inputs []bind.Input, prefix string) iter.Seq2[string, bind.Input] {
	return func(yield func(string, bind.Input) bool) {
		for _, input := range inputs {
			path := prefix + input.Field.Column
			if input.Options != nil && !yield(path, input) {
				return
			}
			if input.Items == nil {
				continue
			}
			for _, kind := range input.Items.Kinds {
				child := path + "."
				if kind.Block != "" {
					child += kind.Block + "."
				}
				for name, field := range optionFields(kind.Inputs, child) {
					if !yield(name, field) {
						return
					}
				}
			}
		}
	}
}

// FieldRelated returns the model whose records the select field chooses,
// nil for a select whose options depend on other fields', and false when
// the form has no field that loads its options under field.
func (r *Resource[M, U]) FieldRelated(field string) (reflect.Type, bool) {
	for path, input := range optionFields(r.inputs, "") {
		if path == field {
			return input.Related, true
		}
	}

	return nil, false
}

// FieldSearches reports whether the select field's options are what its
// SearchResultsFunc finds as the user types.
func (r *Resource[M, U]) FieldSearches(field string) bool {
	for path, input := range optionFields(r.inputs, "") {
		if path == field {
			return input.SearchResults
		}
	}

	return false
}

// FieldOptions returns the options of the select field for query.
func (r *Resource[M, U]) FieldOptions(ctx context.Context, field string, query OptionsQuery) ([]schema.SelectOption, error) {
	for path, input := range optionFields(r.inputs, "") {
		if path == field {
			return input.Options(ctx, boundQuery(ctx, query))
		}
	}

	return nil, web.Errorf(http.StatusNotFound, "Not Found")
}

// FilterRelated returns the model whose records the filter chooses, and
// false when the table has no filter that loads its options under filter.
func (r *Resource[M, U]) FilterRelated(filter string) (reflect.Type, bool) {
	for _, bound := range r.list.Filters {
		if bound.Name == filter && bound.Options != nil {
			return bound.Related, true
		}
	}

	return nil, false
}

// FilterOptions returns the options of the filter for query.
func (r *Resource[M, U]) FilterOptions(ctx context.Context, filter string, query OptionsQuery) ([]schema.SelectOption, error) {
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

// FilterPreloads reports whether the list page sends the relationship
// filter's first options.
func (r *Resource[M, U]) FilterPreloads(filter string) bool {
	for _, bound := range r.list.Filters {
		if bound.Name == filter {
			return bound.Options != nil && bound.Preloads
		}
	}

	return false
}

// OptionLabels returns the labels of the records that record's
// relationship selects hold, by field, but of the fields hidden from the
// user on ctx.
func (r *Resource[M, U]) OptionLabels(ctx context.Context, record any) (schema.OptionLabels, error) {
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return nil, err
	}
	labels, err := r.itemOptionLabels(ctx, record.(*M), access)
	if err != nil {
		return nil, err
	}
	fields := reflect.ValueOf(record.(*M)).Elem()
	for _, input := range r.inputs {
		if input.OptionLabels == nil || input.Related == nil && !input.SearchResults || access.IsHidden(input.Field.Column) {
			continue
		}
		if _, ok := labels[input.Field.Column]; ok {
			continue
		}
		if input.SearchResults {
			label, ok, err := r.searchResultLabel(ctx, record.(*M), input)
			if err != nil {
				return nil, err
			}
			if ok {
				labels[input.Field.Column] = label
			}
			continue
		}
		if input.Link != nil {
			attributes, err := r.editAttributes(record.(*M))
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

// searchResultLabel returns the label of the value that record holds in
// the column of input, a select whose options SearchResultsFunc finds: its
// option's label, or the options of a list's values, and false when the
// select labels none of them.
func (r *Resource[M, U]) searchResultLabel(ctx context.Context, record *M, input bind.Input) (schema.OptionLabel, bool, error) {
	attributes, err := r.editAttributes(record)
	if err != nil {
		return schema.OptionLabel{}, false, err
	}
	var value any
	if raw := attributes[input.Field.Column]; len(raw) == 0 || json.Unmarshal(raw, &value) != nil {
		return schema.OptionLabel{}, false, nil
	}
	values := optionValues(value)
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

func (r *Resource[M, U]) itemOptionLabels(ctx context.Context, record *M, access bind.Access) (schema.OptionLabels, error) {
	labels := schema.OptionLabels{}
	panel, ok := ctx.Value(panelKey{}).(requestPanel)
	if !ok {
		return labels, nil
	}
	var attributes schema.ResourceRecord
	var err error
	for path, input := range optionFields(r.inputs, "") {
		if input.Related == nil && !input.SearchResults || !strings.Contains(path, ".") {
			continue
		}
		if attributes == nil {
			attributes, err = r.editAttributes(record)
			if err != nil {
				return nil, err
			}
			access.Hide(attributes)
		}
		keys := itemOptionValues(r.inputs, attributes, path)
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
		allowed, err := isAllowed(related.AuthorizeViewAny(ctx))
		if err != nil {
			return nil, err
		}
		if !allowed {
			continue
		}
		found, err := input.Options(ctx, bind.OptionsQuery{Base: related.scopedChoices(ctx, keys), Limit: len(keys)})
		if err != nil {
			return nil, err
		}
		labels[path] = schema.OptionLabel{Options: nonNil(found)}
	}

	return labels, nil
}

// itemOptionValues gathers a select's choices across items of the same kind.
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
	var items []schema.ResourceRecord
	if !ok || json.Unmarshal(raw, &items) != nil {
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

// boundQuery returns query as the bound options read it, with the related
// resource's scope as their base.
func boundQuery(ctx context.Context, query OptionsQuery) bind.OptionsQuery {
	bound := bind.OptionsQuery{Search: query.Search, Parents: query.Parents, Record: query.Record, Limit: query.Limit}
	if related, ok := query.Related.(scopedResource); ok {
		bound.Base = related.scopedQuery(ctx)
	}

	return bound
}

// fieldOptions answers GET {resource}/fields/{field}/options with the
// options of the form's select that loads them, [{ "value", "label" }]: a
// relationship select's are the records that ?search= finds, within the
// scope of the related model's resource in the panel, which must let the
// user list them; a select whose options depend on other fields' gets them
// for ?parent=, and one whose SearchResultsFunc finds them gets those of
// ?search=, and for either the user must be allowed to list or create the
// resource's records. A field hidden from the user, or a relationship or
// search-results select that they may not change, is a 403, which shows its
// choice from the page's option labels and never searches. Any other field
// is a 404.
func (pg *resourcePages[U]) fieldOptions(r *web.Request) *web.Response {
	options, ok := pg.resource.(ResourceOptions)
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	field := r.PathValue("field")
	related, ok := options.FieldRelated(field)
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	if fields, ok := pg.resource.(interface {
		fieldAccess(ctx context.Context) (bind.Access, error)
	}); ok {
		access, err := fields.fieldAccess(r)
		if err != nil {
			return web.Fail(err)
		}
		owner, _, nested := strings.Cut(field, ".")
		// A read-only select shows its choice from the page's option labels
		// and never searches.
		if access.IsHidden(owner) || (nested || related != nil || options.FieldSearches(field)) && access.IsLocked(owner) {
			return web.Abort(http.StatusForbidden)
		}
	}
	query := optionsQuery(r)
	if related != nil {
		resource, err := pg.related(r, related)
		if err != nil {
			return web.Fail(err)
		}
		query.Related = resource
	} else {
		canList, err := isAllowed(pg.resource.AuthorizeViewAny(r))
		if err != nil {
			return web.Fail(err)
		}
		canCreate, err := isAllowed(pg.resource.AuthorizeCreate(r))
		if err != nil {
			return web.Fail(err)
		}
		if !canList && !canCreate {
			return web.Abort(http.StatusForbidden)
		}
	}
	found, err := options.FieldOptions(r, field, query)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(nonNil(found))
}

// filterOptions answers GET {resource}/filters/{filter}/options with the
// options of the table's relationship filter, [{ "value", "label" }]: those
// of ?values[]=, the chosen records' keys, or else the records that
// ?search= finds, within the scope of the related model's resource in the
// panel. The user must be allowed to list the resource's records and the
// related ones. Any other filter is a 404.
func (pg *resourcePages[U]) filterOptions(r *web.Request) *web.Response {
	if err := pg.resource.AuthorizeViewAny(r); err != nil {
		return web.Fail(err)
	}
	options, ok := pg.resource.(ResourceOptions)
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	filter := r.PathValue("filter")
	related, ok := options.FilterRelated(filter)
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	query := optionsQuery(r)
	resource, err := pg.related(r, related)
	if err != nil {
		return web.Fail(err)
	}
	query.Related = resource
	found, err := options.FilterOptions(r, filter, query)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(nonNil(found))
}

// related returns the resource of model in the panel when the user may
// list its records, and otherwise an error that answers 403.
func (pg *resourcePages[U]) related(r *web.Request, model reflect.Type) (AnyResource, error) {
	resource, ok := pg.panel.resourceOf(model)
	if !ok {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}
	allowed, err := isAllowed(resource.AuthorizeViewAny(r))
	if err != nil {
		return nil, err
	}
	if !allowed {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return resource, nil
}

// optionsQuery returns what r's query string asks of the options.
func optionsQuery(r *web.Request) OptionsQuery {
	values := r.URL.Query()
	query := OptionsQuery{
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

// optionsLimit is how many chosen options' labels a filter's options
// endpoint answers with at most.
const optionsLimit = 50

// nonNil returns options, or an empty list for none, which the browser
// reads as no options rather than null.
func nonNil(options []schema.SelectOption) []schema.SelectOption {
	if options == nil {
		return []schema.SelectOption{}
	}

	return options
}

// checkSearchResults checks that each select of inputs whose options
// SearchResultsFunc finds chooses values that its OptionLabelsFunc labels:
// each one's value in input, but on an edit, one that stored, the record as
// it is, holds already. A select in a list's items, at any depth, is
// checked item by item, but for an item whose stored item at its place
// holds the same choice, with its errors under the item's path, as
// stops.1.timezone, sections.2.data.timezone for a block's, or
// days.0.stops.1.timezone for a list's in a list.
func (r *Resource[M, U]) checkSearchResults(ctx context.Context, inputs []bind.Input, input map[string]any, stored schema.ResourceRecord) error {
	var invalid validation.Errors
	check := func(field bind.Input, key string, value, was any) error {
		chosen := optionValues(value)
		if len(chosen) == 0 || stored != nil && slices.Equal(optionValues(was), chosen) {
			return nil
		}
		labelled, err := field.OptionLabels(ctx, chosen)
		if err != nil {
			return err
		}
		for _, value := range chosen {
			if !slices.ContainsFunc(labelled, func(option schema.SelectOption) bool { return option.Value == value }) {
				message := "The selected :attribute is invalid."
				if custom, ok := field.Messages["in"]; ok {
					message = custom
				}
				invalid.Add(key, strings.ReplaceAll(message, ":attribute", field.AttributeIn(ctx)))
				return nil
			}
		}
		return nil
	}
	var walk func(inputs []bind.Input, values, kept map[string]any, prefix string) error
	walk = func(inputs []bind.Input, values, kept map[string]any, prefix string) error {
		for _, field := range inputs {
			name := field.Field.Column
			value, sent := values[name]
			if !sent {
				continue
			}
			if field.SearchResults {
				if err := check(field, prefix+name, value, kept[name]); err != nil {
					return err
				}
				continue
			}
			if field.Items == nil {
				continue
			}
			items, _ := value.([]any)
			keptItems, _ := kept[name].([]any)
			for i, item := range items {
				fields, block, data := itemValues(field.Items, item)
				kind, ok := field.Items.Kind(block)
				if !ok {
					continue
				}
				var keeps map[string]any
				if i < len(keptItems) {
					if storedValues, storedBlock, _ := itemValues(field.Items, keptItems[i]); storedBlock == block {
						keeps = storedValues
					}
				}
				path := prefix + name + "." + strconv.Itoa(i) + "."
				if data {
					path += "data."
				}
				if err := walk(kind.Inputs, fields, keeps, path); err != nil {
					return err
				}
			}
		}
		return nil
	}
	kept := map[string]any{}
	for column, raw := range stored {
		var was any
		if json.Unmarshal(raw, &was) == nil {
			kept[column] = was
		}
	}
	if err := walk(inputs, input, kept, ""); err != nil {
		return err
	}
	if len(invalid) > 0 {
		return &web.InputError{Fields: invalid}
	}

	return nil
}

// itemValues returns the values of item, one of a list's, its block's type
// and whether its values are a block's data.
func itemValues(items *bind.Items, item any) (map[string]any, string, bool) {
	values, _ := item.(map[string]any)
	if !items.Blocks {
		return values, "", false
	}
	block, _ := values["type"].(string)
	data, _ := values["data"].(map[string]any)

	return data, block, true
}
