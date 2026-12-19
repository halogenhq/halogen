package halogen

import (
	"context"
	"encoding"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"net/http"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func (pg *resourcePages) withSelection(ctx context.Context, run actionRun, input any) (any, error) {
	if run.action.Selection == nil {
		return input, nil
	}
	// A page's action runs through pages of no resource.
	if pg.resource == nil {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	return pg.resource.selectedInput(ctx, *run.action.Selection, run.values, input)
}

func (r *resource) selectedInput(ctx context.Context, field bind.Field, values map[string]jsontext.Value, input any) (any, error) {
	var held any
	if encoded := values[field.Column]; len(encoded) > 0 {
		if err := json.Unmarshal(encoded, &held); err != nil {
			return nil, err
		}
	}
	sent, ok := held.([]any)
	if held != nil && (!ok || int64(len(sent)) > r.resolved.list.Schema.MaxSelectableRecords) {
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
		route, err := bind.ColumnOf(r.model.Type(), r.resolved.routeKey)
		if err != nil {
			return nil, err
		}
		records, err := r.scoped(ctx).WhereIn(r.resolved.routeKey, keys).Get(ctx)
		if err != nil {
			return nil, err
		}
		for _, record := range records {
			selected = reflect.Append(selected, reflect.ValueOf(record).Elem().FieldByIndex(route.Index))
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

func (r *resource) selection(ctx context.Context, keys []string) (map[string]any, error) {
	route, err := bind.ColumnOf(r.model.Type(), r.resolved.routeKey)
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
		records, err := r.scoped(ctx).WhereIn(r.resolved.routeKey, values).Get(ctx)
		if err != nil {
			return nil, err
		}
		for _, record := range records {
			key, err := r.routeKeyOf(record)
			if err != nil {
				return nil, err
			}
			selected[key] = record
		}
	}
	return selected, nil
}

func (pg *resourcePages) collect(r *web.Request, trace trace, run actionRun, keys []string) ([]schema.RecordOutcome, *bind.Result, error) {
	action := run.action
	selected, err := pg.resource.selection(r, keys)
	if err != nil {
		return nil, nil, err
	}
	outcomes := make([]schema.RecordOutcome, len(keys))
	var allowed []int
	for i, key := range keys {
		outcomes[i] = schema.RecordOutcome{Key: key, Outcome: schema.OutcomeRejected}
		if record := selected[key]; record != nil {
			outcomes[i].Title = pg.titleOf(r, record)
			allowedNow, err := pg.allows(r, action, record)
			if err != nil {
				return nil, nil, err
			}
			if allowedNow {
				allowed = append(allowed, i)
			}
		}
	}
	var result *bind.Result
	var ran []int
	if len(allowed) > 0 {
		err = pg.runTransaction(r, action, requiresVersion(action), func(tx *web.Request) error {
			var records []any
			var snapshots []actionSnapshot
			for _, i := range allowed {
				key := keys[i]
				record, err := pg.resource.lockRecord(tx, selected[key])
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
				if sent, ok := run.versions[key]; ok && requiresVersion(action) {
					current, err := pg.resource.recordVersion(tx, record)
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
				result, err = action.HandleCollection(w, records, run.input)
				if err != nil {
					return err
				}
				for i, record := range records {
					if err := snapshots[i].dispatch(w, record, pg.resource.Labels().Slug, keys[ran[i]], action.Schema.Name, run.batch); err != nil {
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
		outcomes[i] = pg.outcomeOf(r, keys[i], selected[keys[i]], err)
	}
	return outcomes, result, nil
}
