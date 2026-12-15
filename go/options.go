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
	Related anyResource
	// Limit is how many options to find at most in place of the field's or
	// the filter's own limit, or 0 for that one.
	Limit int
}

type scopedResource interface {
	anyResource
	modelType() reflect.Type
	scopedQuery(ctx context.Context) any
	scopedChoices(ctx context.Context, keys []string) any
	holdsAll(ctx context.Context, keys []any) (bool, error)
	// The first record that the user may reach whose title column holds value.
	keysByTitle(ctx context.Context, title, key, value string) ([]any, error)
	// One answer for each of records, in their order.
	reached(ctx context.Context, records []any) ([]bool, error)
	scopedRows(ctx context.Context, scope string) (*db.Query, string)
}

func (r *Resource[M, U]) modelType() reflect.Type {
	return reflect.TypeFor[M]()
}

func (r *Resource[M, U]) scopedQuery(ctx context.Context) any {
	return r.scoped(ctx)
}

func (r *Resource[M, U]) scopedChoices(ctx context.Context, keys []string) any {
	return r.scoped(ctx).WhereIn(r.keyColumn, keys)
}

func (r *Resource[M, U]) holdsAll(ctx context.Context, keys []any) (bool, error) {
	count, err := r.scoped(ctx).WhereIn(r.keyColumn, keys).Count(ctx)

	return count == len(keys), err
}

func (p *Panel[U]) resourceOf(model reflect.Type) (scopedResource, bool) {
	for _, resource := range p.resources {
		if scoped, ok := resource.(scopedResource); ok && scoped.modelType() == model {
			return scoped, true
		}
	}

	return nil, false
}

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

func (r *Resource[M, U]) fieldRelated(field string) (reflect.Type, bool) {
	for path, input := range optionFields(r.inputs, "") {
		if path == field {
			return input.Related, true
		}
	}

	return nil, false
}

func (r *Resource[M, U]) fieldSearches(field string) bool {
	for path, input := range optionFields(r.inputs, "") {
		if path == field {
			return input.SearchResults
		}
	}

	return false
}

func (r *Resource[M, U]) fieldOptions(ctx context.Context, field string, query optionsQuery) ([]schema.SelectOption, error) {
	for path, input := range optionFields(r.inputs, "") {
		if path == field {
			return input.Options(ctx, boundQuery(ctx, query))
		}
	}

	return nil, web.Errorf(http.StatusNotFound, "Not Found")
}

func (r *Resource[M, U]) filterRelated(filter string) (reflect.Type, bool) {
	for _, bound := range r.list.Filters {
		if bound.Name == filter && bound.Options != nil {
			return bound.Related, true
		}
	}

	return nil, false
}

func (r *Resource[M, U]) filterOptions(ctx context.Context, filter string, query optionsQuery) ([]schema.SelectOption, error) {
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

func (r *Resource[M, U]) filterPreloads(filter string) bool {
	for _, bound := range r.list.Filters {
		if bound.Name == filter {
			return bound.Options != nil && bound.Preloads
		}
	}

	return false
}

func (r *Resource[M, U]) optionLabels(ctx context.Context, record any) (schema.OptionLabels, error) {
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

// False when the select labels none of the values.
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
		allowed, err := isAllowed(related.authorizeViewAny(ctx))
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

func boundQuery(ctx context.Context, query optionsQuery) bind.OptionsQuery {
	bound := bind.OptionsQuery{Search: query.Search, Parents: query.Parents, Record: query.Record, Limit: query.Limit}
	if related, ok := query.Related.(scopedResource); ok {
		bound.Base = related.scopedQuery(ctx)
	}

	return bound
}

// A locked select is a 403: the page's option labels already show its choice, and nothing is searched.
func (pg *resourcePages[U]) fieldOptions(r *web.Request) *web.Response {
	field := r.PathValue("field")
	related, ok := pg.resource.fieldRelated(field)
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
	if access.IsHidden(owner) || (nested || related != nil || pg.resource.fieldSearches(field)) && access.IsLocked(owner) {
		return web.Abort(http.StatusForbidden)
	}
	query := optionsQueryOf(r)
	if related != nil {
		resource, err := pg.related(r, related)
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
	found, err := pg.resource.fieldOptions(r, field, query)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(nonNil(found))
}

func (pg *resourcePages[U]) filterOptions(r *web.Request) *web.Response {
	if err := pg.resource.authorizeViewAny(r); err != nil {
		return web.Fail(err)
	}
	filter := r.PathValue("filter")
	related, ok := pg.resource.filterRelated(filter)
	if !ok {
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

func (pg *resourcePages[U]) related(r *web.Request, model reflect.Type) (anyResource, error) {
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

// An edit keeps a choice that the stored record already holds, though the search no longer labels it.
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
				if custom, ok := field.MessagesIn(ctx)["in"]; ok {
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

func itemValues(items *bind.Items, item any) (map[string]any, string, bool) {
	values, _ := item.(map[string]any)
	if !items.Blocks {
		return values, "", false
	}
	block, _ := values["type"].(string)
	data, _ := values["data"].(map[string]any)

	return data, block, true
}
