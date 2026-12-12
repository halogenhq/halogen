package halogen

import (
	"context"
	"encoding"
	"encoding/json/v2"
	"net/http"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func (pg *resourcePages[U]) withSelection(r *web.Request, action *bind.Action, input any, err error) (any, error) {
	if err != nil || action.Selection == nil {
		return input, err
	}
	resource, ok := pg.resource.(interface {
		selectedInput(*web.Request, bind.Field, any) (any, error)
	})
	if !ok {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	return resource.selectedInput(r, *action.Selection, input)
}

func (r *Resource[M, U]) selectedInput(req *web.Request, field bind.Field, input any) (any, error) {
	body, err := req.Bind[map[string]any]()
	if err != nil {
		return nil, err
	}
	sent, ok := body[field.Column].([]any)
	if body[field.Column] != nil && (!ok || int64(len(sent)) > r.list.Schema.MaxSelectableRecords) {
		return nil, web.Errorf(http.StatusUnprocessableEntity, "Invalid selection")
	}
	keys := make([]any, 0, len(sent))
	for _, value := range sent {
		if key, ok := selectedKey(field.Type.Elem(), value); ok {
			keys = append(keys, key)
		}
	}
	selected := reflect.MakeSlice(field.Type, 0, len(keys))
	if len(keys) > 0 {
		route, err := bind.ColumnOf(reflect.TypeFor[M](), r.routeKey)
		if err != nil {
			return nil, err
		}
		records, err := r.scoped(req).WhereIn(r.routeKey, keys).Get(req)
		if err != nil {
			return nil, err
		}
		for i := range records {
			selected = reflect.Append(selected, reflect.ValueOf(&records[i]).Elem().FieldByIndex(route.Index))
		}
	}
	result := reflect.New(reflect.TypeOf(input)).Elem()
	result.Set(reflect.ValueOf(input))
	result.FieldByIndex(field.Index).Set(selected)
	return result.Interface(), nil
}

func selectedKey(t reflect.Type, value any) (any, bool) {
	key := reflect.New(t)
	switch value := value.(type) {
	case string:
		if t.Kind() == reflect.String {
			key.Elem().SetString(value)
			return key.Elem().Interface(), true
		}
		if decoder, ok := key.Interface().(encoding.TextUnmarshaler); ok {
			err := decoder.UnmarshalText([]byte(value))
			return key.Elem().Interface(), err == nil
		}
		if strings.TrimSpace(value) != "null" && json.Unmarshal([]byte(value), key.Interface()) == nil {
			return key.Elem().Interface(), true
		}
	case float64:
		if json.Unmarshal([]byte(versionText(value)), key.Interface()) == nil {
			return key.Elem().Interface(), true
		}
	}
	return nil, false
}

type collectionSource interface {
	recordLocks
	selection(context.Context, []string) (map[string]any, error)
}

func (r *Resource[M, U]) selection(ctx context.Context, keys []string) (map[string]any, error) {
	route, err := bind.ColumnOf(reflect.TypeFor[M](), r.routeKey)
	if err != nil {
		return nil, err
	}
	selected := make(map[string]any, len(keys))
	for chunk := range slices.Chunk(keys, 500) {
		values := make([]any, 0, len(chunk))
		for _, text := range chunk {
			if value, ok := selectedKey(route.Type, text); ok {
				values = append(values, value)
			}
		}
		if len(values) == 0 {
			continue
		}
		records, err := r.scoped(ctx).WhereIn(r.routeKey, values).Get(ctx)
		if err != nil {
			return nil, err
		}
		for i := range records {
			key, err := r.RouteKey(&records[i])
			if err != nil {
				return nil, err
			}
			selected[key] = &records[i]
		}
	}
	return selected, nil
}

func (pg *resourcePages[U]) runCollection(r *web.Request, trace trace, action *bind.Action, keys []string, versions map[string]any, input any) *web.Response {
	outcome, result, err := pg.collect(r, trace, action, keys, versions, input)
	if err != nil {
		return web.Fail(err)
	}
	inertia.Flash(r, "bulkOutcome", outcome)
	if result != nil {
		return pg.panel.respond(r, result)
	}
	if err := pg.bulkToast(r, action, outcome); err != nil {
		return web.Fail(err)
	}
	return web.Back()
}

func (pg *resourcePages[U]) collect(r *web.Request, trace trace, action *bind.Action, keys []string, versions map[string]any, input any) (schema.BulkOutcome, *bind.Result, error) {
	source, ok := pg.resource.(collectionSource)
	if !ok {
		return schema.BulkOutcome{}, nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	selected, err := source.selection(r, keys)
	if err != nil {
		return schema.BulkOutcome{}, nil, err
	}
	outcome := schema.BulkOutcome{Records: make([]schema.RecordOutcome, len(keys))}
	var allowed []int
	for i, key := range keys {
		outcome.Records[i] = schema.RecordOutcome{Key: key, Outcome: schema.OutcomeRejected}
		if record := selected[key]; record != nil {
			allowedNow, err := pg.allows(r, action, record)
			if err != nil {
				return schema.BulkOutcome{}, nil, err
			}
			if allowedNow {
				allowed = append(allowed, i)
			}
		}
	}
	var result *bind.Result
	var ran []int
	if len(allowed) > 0 {
		err = pg.runTransaction(r, requiresVersion(action), func(tx *web.Request) error {
			var records []any
			var snapshots []actionSnapshot
			for _, i := range allowed {
				key := keys[i]
				record, err := source.lockRecord(tx, selected[key])
				if web.StatusOf(err) == http.StatusNotFound {
					continue
				}
				if err != nil {
					return err
				}
				ok, err := pg.allows(tx, action, record)
				if err != nil {
					return err
				}
				if !ok {
					continue
				}
				if sent, ok := versions[key]; ok && requiresVersion(action) {
					current, err := source.recordVersion(tx, record)
					if err != nil {
						return err
					}
					if current.String() != versionText(sent) {
						continue
					}
				}
				ran = append(ran, i)
				records = append(records, record)
				snapshots = append(snapshots, snapshotOf(pg.resource, record))
			}
			if len(records) == 0 {
				return nil
			}
			return trace.write(tx, func(w *web.Request) error {
				var err error
				result, err = action.HandleCollection(w, records, input)
				if err != nil {
					return err
				}
				batch, _ := w.Value(batchKey{}).(string)
				for i, record := range records {
					if err := snapshots[i].dispatch(w, record, pg.resource.Labels().Slug, keys[ran[i]], action.Schema.Name, batch); err != nil {
						return err
					}
				}
				return nil
			})
		})
	}
	if err != nil {
		ran = allowed
		result = nil
	}
	for _, i := range ran {
		outcome.Records[i] = pg.outcomeOf(r, keys[i], err)
	}
	return outcome, result, nil
}
