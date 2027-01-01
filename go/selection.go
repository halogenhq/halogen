package halogen

import (
	"context"
	"encoding"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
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

// chosen returns an outcome for each of keys, a rejection with its reason for one that the run leaves out, and the records
// that the run takes, by their place in keys.
func (pg *resourcePages) chosen(r *web.Request, run actionRun, keys []string) ([]schema.RecordOutcome, map[int]any, error) {
	selected, err := pg.resource.selection(r, keys)
	if err != nil {
		return nil, nil, err
	}
	outcomes := make([]schema.RecordOutcome, len(keys))
	taken := map[int]any{}
	for i, key := range keys {
		record := selected[key]
		if record == nil {
			outcomes[i] = schema.RecordOutcome{Key: key, Outcome: schema.OutcomeRejected}
			continue
		}
		title := pg.titleOf(r, record)
		refusal, err := pg.refusal(r, run, key, record)
		if err != nil {
			return nil, nil, err
		}
		if outcomes[i] = pg.outcomeOf(r, key, title, refusal); refusal == nil {
			taken[i] = record
		}
	}

	return outcomes, taken, nil
}

func (pg *resourcePages) collect(r *web.Request, trace trace, run actionRun, keys []string) ([]schema.RecordOutcome, *bind.Result, error) {
	action := run.action
	outcomes, taken, err := pg.chosen(r, run, keys)
	if err != nil {
		return nil, nil, err
	}
	allowed := slices.Sorted(maps.Keys(taken))
	if action.Downloads {
		return pg.collectFile(r, trace, run, outcomes, allowed, taken)
	}
	var result *bind.Result
	var ran []int
	if len(allowed) > 0 {
		err = pg.runTransaction(r, action, requiresVersion(action), func(tx *web.Request) error {
			var records []any
			for _, i := range allowed {
				key := keys[i]
				record, err := pg.resource.lockRecord(tx, taken[i])
				if web.StatusOf(err) == http.StatusNotFound {
					outcomes[i].Outcome = schema.OutcomeRejected
					continue
				}
				if err != nil {
					return err
				}
				refusal, err := pg.refusal(tx, run, key, record)
				if err != nil {
					return err
				}
				if refusal != nil {
					outcomes[i] = pg.outcomeOf(tx, key, outcomes[i].Title, refusal)
					continue
				}
				ran = append(ran, i)
				records = append(records, record)
			}
			if len(records) == 0 {
				return nil
			}
			result, err = pg.handleTogether(tx, trace, run, outcomes, ran, records)
			return err
		})
	}
	if err != nil {
		ran = allowed
		result = nil
	}
	for _, i := range ran {
		outcomes[i] = pg.outcomeOf(r, keys[i], outcomes[i].Title, err)
	}
	return outcomes, result, nil
}

// collectFile runs a download, whose file is written once a transaction would be over. The run of its link takes every
// record or none: the toast of the click named those that its file leaves out.
func (pg *resourcePages) collectFile(r *web.Request, trace trace, run actionRun, outcomes []schema.RecordOutcome, allowed []int, taken map[int]any) ([]schema.RecordOutcome, *bind.Result, error) {
	if len(allowed) == 0 || run.isLink && len(allowed) < len(outcomes) {
		for _, i := range allowed {
			outcomes[i].Outcome = schema.OutcomeNotAttempted
		}
		return outcomes, nil, nil
	}
	records := make([]any, len(allowed))
	for at, i := range allowed {
		records[at] = taken[i]
	}
	result, err := pg.handleTogether(r, trace, run, outcomes, allowed, records)
	if err != nil {
		for _, i := range allowed {
			outcomes[i] = pg.outcomeOf(r, outcomes[i].Key, outcomes[i].Title, err)
		}
		return outcomes, nil, nil
	}

	return outcomes, result, nil
}

// handleTogether runs the action once on records, whose places in outcomes are ran, and tells of each.
func (pg *resourcePages) handleTogether(r *web.Request, trace trace, run actionRun, outcomes []schema.RecordOutcome, ran []int, records []any) (*bind.Result, error) {
	snapshots := make([]actionSnapshot, len(records))
	for i, record := range records {
		snapshots[i] = snapshotOf(pg.resource, record)
	}
	var result *bind.Result
	err := trace.write(r, func(w *web.Request) error {
		var err error
		if result, err = run.action.HandleCollection(w, records, run.input); err != nil {
			return err
		}
		for i, record := range records {
			if err := snapshots[i].dispatch(w, record, pg.resource.Labels().Slug, outcomes[ran[i]].Key, run.action.Schema.Name, run.batch); err != nil {
				return err
			}
		}
		return nil
	})

	return result, err
}
