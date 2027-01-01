package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"io"
	"iter"
	"slices"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/rate"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// The columns of the Activity page's file, in its order, each under its words in the catalog.
var activityColumns = []string{"time", "actor", "event", "resource", "record", "record_key", "field", "before", "after"}

// activityExporter returns what the dialog offers, or nil for a user who may not export the page.
func (p *panel) activityExporter(ctx context.Context) (*schema.Exporter, error) {
	if p.activity.export == nil {
		return nil, nil
	}
	if allowed, err := isAllowed(p.activity.export.Check(ctx)); err != nil || !allowed {
		return nil, err
	}
	exporter := &schema.Exporter{Formats: []schema.ExportFormat{schema.ExportFormatCSV}}
	for _, name := range activityColumns {
		exporter.Columns = append(exporter.Columns, schema.ExportColumn{Name: name, Label: p.trans(ctx, "activity.column."+name, nil), Selected: new(true)})
	}

	return exporter, nil
}

func (p *panel) storeActivityExport(r *web.Request) *web.Response {
	sent, err := r.Bind[exportBody]()
	if err != nil {
		return web.Fail(err)
	}
	if _, err := rate.Attempt(r, "halogen.exports:"+files.Owner(auth.ID(r)), exportLimit); err != nil {
		return web.Fail(err)
	}
	if _, err := p.chooseActivityExport(r, sent); err != nil {
		return web.Fail(err)
	}
	// The link has all that the dialog sent, so the log is read for whoever opens it.
	choice, err := json.Marshal(sent)
	if err != nil {
		return web.Fail(err)
	}
	link, err := urls.TemporarySignedRoute(r, p.routeName(activitySlug, exportsRoute+".stream"), exportStreamLifetime, routeParams(r, "export", string(choice))...)
	if err != nil {
		return web.Fail(err)
	}

	return inertia.Location(link)
}

func (p *panel) streamActivityExport(r *web.Request) *web.Response {
	if !r.HasValidSignature() {
		return web.Abort(403)
	}
	var sent exportBody
	if err := json.Unmarshal([]byte(r.URL.Query().Get("export")), &sent); err != nil {
		return web.Abort(404)
	}
	columns, err := p.chooseActivityExport(r, sent)
	if err != nil {
		return web.Fail(err)
	}
	asked, err := p.activityAsked(r, sent.Query)
	if err != nil {
		return web.Fail(err)
	}
	headers, protected := make([]string, len(columns)), make([]bool, len(columns))
	for i, name := range columns {
		headers[i], protected[i] = p.trans(r, "activity.column."+name, nil), true
	}
	dispatch(r, ExportDownloaded{Panel: p.path, Resource: activitySlug, Actor: auth.ID(r)})
	format := export.CSV{}

	return web.StreamDownload(activitySlug+"."+format.Extension(), func(w io.Writer) error {
		ctx, cancel := context.WithTimeout(r, export.Timeout)
		defer cancel()

		return format.Write(w, headers, protected, asked.exported(ctx, columns))
	}).WithHeader("Content-Type", format.ContentType())
}

// chooseActivityExport returns the columns that sent chooses, in the file's order.
func (p *panel) chooseActivityExport(ctx context.Context, sent exportBody) ([]string, error) {
	if format := (export.CSV{}); sent.Format != "" && sent.Format != format.ID() {
		return nil, refusedInput("format", p.trans(ctx, "exports.format.unknown", nil))
	}
	if sent.Columns == nil {
		return activityColumns, nil
	}
	for _, name := range sent.Columns {
		if !slices.Contains(activityColumns, name) {
			return nil, refusedInput("columns", p.trans(ctx, "exports.columns.unknown", map[string]string{"column": name}))
		}
	}
	if len(sent.Columns) == 0 {
		return nil, refusedInput("columns", p.trans(ctx, "exports.columns.required", nil))
	}

	return slices.DeleteFunc(slices.Clone(activityColumns), func(name string) bool { return !slices.Contains(sent.Columns, name) }), nil
}

// exported returns the rows of the file: one for each field that an entry changed, and one for an entry without any.
func (a askedActivity) exported(ctx context.Context, columns []string) iter.Seq2[[]export.Cell, error] {
	tellsChanges := slices.ContainsFunc(columns, func(name string) bool { return name == "field" || name == "before" || name == "after" })
	zone := i18n.Timezone(ctx)
	cells := func(row activityRow, change map[string]string) []export.Cell {
		resource := optional.Value(row.Resource)
		texts := map[string]string{
			"time": row.CreatedAt.In(zone).Format(time.RFC3339), "actor": optional.Value(row.Actor), "event": row.Label, "resource": resource,
			"record": optional.Value(row.Record), "record_key": optional.Value(row.RecordKey), "field": change["field"], "before": change["before"], "after": change["after"],
		}
		if label, ok := a.listing.labels[resource]; ok {
			texts["resource"] = label
		}
		written := make([]export.Cell, len(columns))
		for i, name := range columns {
			written[i].Text = texts[name]
		}

		return written
	}
	changed := a.listing.panel.trans(ctx, "activity.changed", nil)

	return func(yield func([]export.Cell, error) bool) {
		for row, err := range a.entries(ctx) {
			if err != nil {
				yield(nil, err)
				return
			}
			if !tellsChanges || len(row.Entry.Changes) == 0 {
				if !yield(cells(row, nil), nil) {
					return
				}
				continue
			}
			for _, change := range row.Entry.Changes {
				if !yield(cells(row, changeTexts(change, changed)), nil) {
					return
				}
			}
		}
	}
}

// entries returns the rows of every page.
func (a askedActivity) entries(ctx context.Context) iter.Seq2[activityRow, error] {
	return func(yield func(activityRow, error) bool) {
		var shown []shownRow
		read := func() bool {
			rows, err := a.listing.rows(ctx, shown)
			if err != nil {
				yield(activityRow{}, err)
				return false
			}
			shown = shown[:0]
			for _, row := range rows {
				if !yield(row, nil) {
					return false
				}
			}

			return true
		}
		for of, err := range a.listing.seen(ctx, a.query) {
			if err != nil {
				yield(activityRow{}, err)
				return
			}
			if shown = append(shown, of); len(shown) == activityChunk && !read() {
				return
			}
		}
		read()
	}
}

// changeTexts returns the cells of change, whose cases conformance/vectors/activity-cells.json has. A masked one says
// changed.
func changeTexts(change schema.ActivityChange, changed string) map[string]string {
	if optional.Value(change.Masked) {
		return map[string]string{"field": change.Label, "after": changed}
	}
	labels := map[string]string{}
	for _, option := range slices.Concat(offeredOptions(change.Component), change.OptionLabels[change.Field].Options) {
		labels[option.Value] = option.Label
	}

	return map[string]string{"field": change.Label, "before": changeText(change.Old, labels), "after": changeText(change.New, labels)}
}

// offeredOptions returns the options that a field offers on the page, whichever kind of field has them.
func offeredOptions(component *schema.Component) []schema.SelectOption {
	if component == nil {
		return nil
	}
	var field struct {
		Options      []schema.SelectOption `json:"options"`
		OptionGroups []schema.OptionGroup  `json:"optionGroups"`
	}
	data, err := json.Marshal(component)
	// A host's own component may call something else its options.
	if err != nil || json.Unmarshal(data, &field) != nil {
		return nil
	}
	for _, group := range field.OptionGroups {
		field.Options = append(field.Options, group.Options...)
	}

	return field.Options
}

func changeText(value jsontext.Value, labels map[string]string) string {
	if len(value) == 0 || value.Kind() == 'n' {
		return ""
	}
	var items []jsontext.Value
	if value.Kind() == '[' && json.Unmarshal(value, &items) == nil &&
		!slices.ContainsFunc(items, func(item jsontext.Value) bool { return item.Kind() == '[' || item.Kind() == '{' }) {
		texts := make([]string, len(items))
		for i, item := range items {
			texts[i] = changeText(item, labels)
		}

		return strings.Join(texts, ", ")
	}
	if kind := value.Kind(); kind == '[' || kind == '{' {
		compact := value.Clone()
		_ = compact.Compact()

		return string(compact)
	}
	text := keyOf(value)
	if label, ok := labels[text]; ok && value.Kind() != 't' && value.Kind() != 'f' {
		return label
	}

	return text
}
