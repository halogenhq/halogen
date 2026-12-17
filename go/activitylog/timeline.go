package activitylog

import (
	"bytes"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"slices"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/pagination"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// The event of a page's save, whose entry holds the page's path as its resource and no record.
const pageSaved = "page_saved"

var events = []string{"created", "updated", "deleted", pageSaved, "logged_in", "logged_out", "password_reset", "authorization_denied", "export_downloaded", "import_started", "import_finished", "import_failed", "import_cancelled"}

type timeline struct {
	schema.ActivityPage
	scroll pagination.ScrollMetadata
}

func (t timeline) ScrollMetadata() pagination.ScrollMetadata { return t.scroll }

// Timeline loads the most recent twenty changes only when the View page
// asks for activity. The next cursor belongs to this prop alone.
func (l *Log[U]) Timeline(r *web.Request, p halogen.ActivityPanel[U], res halogen.ActivityResource, key string) *inertia.Prop {
	page := r.PageNamed("activity", 20)
	return inertia.Optional(func(ctx context.Context) (*inertia.Prop, error) {
		rows, err := l.record(p.Path, res.Labels.Slug, key).CursorPaginate[Entry](ctx, page)
		if err != nil {
			return nil, err
		}
		actors, err := users(ctx, l.recordActors(rows.Items()))
		if err != nil {
			return nil, err
		}
		projection, err := project(ctx, res)
		if err != nil {
			return nil, err
		}
		sizes, err := l.batchSizes(ctx, p.Path, rows.Items())
		if err != nil {
			return nil, err
		}
		data := timeline{scroll: rows.ScrollMetadata()}
		for _, stored := range rows.Items() {
			entry, err := entryFor(ctx, p, stored, projection, actors, sizes)
			if err != nil {
				return nil, err
			}
			data.Data = append(data.Data, entry)
		}
		return inertia.Scroll(data), nil
	})
}

func (l *Log[U]) recordActors(rows []Entry) *model.Builder[U] {
	var ids []string
	for _, row := range rows {
		if row.UserID != nil {
			ids = append(ids, *row.UserID)
		}
	}
	return model.Query[U]().WhereIn(userKey[U](), ids)
}

func userKey[U any]() string {
	key, _ := bind.KeyColumn(reflect.TypeFor[U]())
	return key
}

func users[U auth.Authenticatable](ctx context.Context, q *model.Builder[U]) (map[string]*U, error) {
	rows, err := q.Get(ctx)
	if err != nil {
		return nil, err
	}
	actors := map[string]*U{}
	for i := range rows {
		actors[rows[i].AuthIdentifier()] = &rows[i]
	}
	return actors, nil
}

type projection struct {
	label   string
	fields  []schema.Component
	hide    func(schema.ResourceRecord)
	actions map[string]string
}

func project(ctx context.Context, res halogen.ActivityResource) (*projection, error) {
	declared, hide, err := res.Schema(ctx)
	if err != nil {
		return nil, err
	}
	pr := &projection{label: res.Labels.In(ctx).ModelLabel, hide: hide, actions: map[string]string{}}
	pr.collect(declared.Form.Components)
	pr.labels(declared.Table.RecordActions)
	pr.labels(declared.Table.ToolbarActions)
	pr.labels(declared.Table.HeaderActions)
	return pr, nil
}

func projectPage(ctx context.Context, page halogen.ActivityPage) (*projection, error) {
	form, hide, err := page.Form(ctx)
	if err != nil {
		return nil, err
	}
	pr := &projection{label: page.Title(ctx), hide: hide}
	pr.collect(form.Components)
	return pr, nil
}

func (pr *projection) labels(items []schema.ActionItem) {
	for _, item := range items {
		if item.Group != nil {
			pr.labels(item.Group.Group)
		} else if item.Action != nil {
			pr.actions[item.Action.Name] = item.Action.Label
		}
	}
}

func (pr *projection) collect(components []schema.Component) {
	for _, c := range components {
		if bind.FieldOf(c) != "" {
			pr.fields = append(pr.fields, c)
			continue
		}
		var children []schema.Component
		if json.Unmarshal(c.Props["children"], &children) == nil {
			pr.collect(children)
		}
	}
}

func (pr *projection) changes(changes []halogen.FieldChange) []schema.ActivityChange {
	old, current := schema.ResourceRecord{}, schema.ResourceRecord{}
	for _, change := range changes {
		old[change.Field] = change.Old
		current[change.Field] = change.New
	}
	pr.hide(old)
	pr.hide(current)

	return changesOf(pr.fields, old, current)
}

func changesOf(fields []schema.Component, old, current schema.ResourceRecord) []schema.ActivityChange {
	var shown []schema.ActivityChange
	for _, c := range fields {
		name := bind.FieldOf(c)
		if old[name] == nil || current[name] == nil {
			continue
		}
		if bind.EditsRelated(c) {
			shown = append(shown, relatedChanges(c, old[name], current[name])...)
			continue
		}
		var label string
		if json.Unmarshal(c.Props["label"], &label) != nil {
			label = name
		}
		field := schema.ActivityChange{Field: name, Label: label, Old: old[name], New: current[name], Component: &c}
		if string(field.Old) == `"[redacted]"` || string(field.New) == `"[redacted]"` {
			field.Masked = new(true)
			field.Old, field.New, field.Component = jsontext.Value("null"), jsontext.Value("null"), nil
		}
		shown = append(shown, field)
	}
	return shown
}

// The fields of a related record that a save of the form changed, each named after the relationship.
func relatedChanges(layout schema.Component, old, current jsontext.Value) []schema.ActivityChange {
	var relationship schema.LayoutRelationship
	var children []schema.Component
	was, is := schema.ResourceRecord{}, schema.ResourceRecord{}
	if json.Unmarshal(layout.Props["relationship"], &relationship) != nil || json.Unmarshal(layout.Props["children"], &children) != nil ||
		json.Unmarshal(old, &was) != nil || json.Unmarshal(current, &is) != nil {
		return nil
	}
	related := &projection{}
	related.collect(children)
	if was == nil {
		was = schema.ResourceRecord{}
	}
	for _, field := range related.fields {
		if name := bind.FieldOf(field); was[name] == nil {
			was[name] = jsontext.Value("null")
		}
	}
	var changed []schema.ActivityChange
	for _, change := range changesOf(related.fields, was, is) {
		if bytes.Equal(change.Old, change.New) {
			continue
		}
		change.Field = relationship.Name + "." + change.Field
		change.Label = relationship.Label + ": " + change.Label
		changed = append(changed, change)
	}

	return changed
}

// One aggregate for the whole page, over the records whose actions committed, shown here or not.
func (l *Log[U]) batchSizes(ctx context.Context, panel string, rows []Entry) (map[string]int64, error) {
	var ids []string
	for _, row := range rows {
		if row.Batch != nil && !slices.Contains(ids, *row.Batch) {
			ids = append(ids, *row.Batch)
		}
	}
	if len(ids) == 0 {
		return nil, nil
	}
	type total struct {
		Batch   string
		Counted int64
	}
	counts, err := db.Table(l.table).WhereEq("panel", panel).WhereIn("batch", ids).
		SelectRaw("batch, count(*) as counted").GroupBy("batch").Get[total](ctx)
	if err != nil {
		return nil, err
	}
	sizes := make(map[string]int64, len(counts))
	for _, count := range counts {
		sizes[count.Batch] = count.Counted
	}
	return sizes, nil
}

// A client shows by its name, never its token.
func originFor(stored *db.JSON[halogen.Origin]) *schema.ActivityOrigin {
	if stored == nil || !slices.Contains([]schema.ActivityOriginKind{schema.ActivityOriginKindMCP, schema.ActivityOriginKindAPI, schema.ActivityOriginKindAssistant}, stored.V.Kind) {
		return nil
	}
	shown := &schema.ActivityOrigin{Kind: stored.V.Kind}
	if stored.V.Client != "" {
		shown.Client = &stored.V.Client
	}

	return shown
}

func entryFor[U auth.Authenticatable](ctx context.Context, p halogen.ActivityPanel[U], row Entry, pr *projection, actors map[string]*U, sizes map[string]int64) (schema.ActivityEntry, error) {
	e := schema.ActivityEntry{ID: row.ID, Event: row.Event, Origin: originFor(row.Origin), Resource: row.Resource, RecordKey: row.RecordKey, CreatedAt: row.CreatedAt.UTC().Format(time.RFC3339Nano)}
	if row.UserID != nil && actors[*row.UserID] != nil {
		actor, err := p.User(actors[*row.UserID])
		if err != nil {
			return e, err
		}
		e.Actor = &actor
	}
	if pr != nil && (row.RecordKey != nil || row.Event == pageSaved) {
		e.ResourceLabel = &pr.label
		e.Changes = pr.changes(row.Changes.V)
	}
	switch {
	case slices.Contains(events[:3], row.Event):
		e.Kind = schema.ActivityKind(row.Event)
		e.Label = p.Message(ctx, "activity.event."+row.Event, nil)
	case row.Event == pageSaved:
		e.Kind = schema.ActivityKindUpdated
		e.Label = p.Message(ctx, "activity.event."+row.Event, nil)
	case row.RecordKey == nil && slices.Contains(events[4:], row.Event):
		e.Kind = schema.ActivityKindSecurity
		e.Label = p.Message(ctx, "activity.event."+row.Event, nil)
		for _, d := range row.Changes.V {
			e.Changes = append(e.Changes, schema.ActivityChange{Field: d.Field, Label: p.Message(ctx, "activity.detail."+d.Field, nil), Old: jsontext.Value("null"), New: d.New})
		}
	default:
		e.Kind = schema.ActivityKindAction
		if pr != nil {
			e.Label = pr.actions[row.Event]
		}
		if e.Label == "" {
			e.Label = bind.Field{Column: strings.ReplaceAll(row.Event, "-", "_")}.Label()
		}
		if row.Batch != nil {
			e.Kind = schema.ActivityKindBulkAction
			e.BatchSize = new(sizes[*row.Batch])
		}
	}
	return e, nil
}
