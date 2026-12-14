package halogen

import (
	"context"
	"fmt"
	"net/http"
	"reflect"
	"runtime"
	"slices"
	"sync"
	"weak"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// ExportSchema is a resource's export, such as an *export.Exporter, which
// the resource resolves over its model when the panel registers.
type ExportSchema interface {
	BindExport(probe *bind.Probe) (bind.Exporter, error)
}

// ImportSchema is a resource's import, such as an *imports.Importer, which
// the resource resolves over its model when the panel registers.
type ImportSchema interface {
	BindImport(probe *bind.Probe) (bind.Importer, error)
}

// Export sets the export of the resource's list, which build returns over
// p, a probe of the model. The policy's Export decides who may run it,
// after ViewAny:
//
//	resource.Export(func(p *models.Post) *export.Exporter {
//		return export.New(export.NewColumn(&p.CanonicalURL).Label("Original URL"))
//	})
func (r *Resource[M, U]) Export[E ExportSchema](build func(p *M) E) *Resource[M, U] {
	r.exporter = func(probe *bind.Probe, p *M) (bind.Exporter, error) { return build(p).BindExport(probe) }

	return r
}

// Import sets the import of the resource's records, which build returns
// over p, a probe of the model. The policy's Import decides who may run it,
// or else its Create, or its ViewAny for an import that only updates:
//
//	resource.Import(func(p *models.Subscriber) *imports.Importer {
//		return imports.New(imports.NewColumn(&p.Email).RequiredMapping())
//	})
func (r *Resource[M, U]) Import[I ImportSchema](build func(p *M) I) *Resource[M, U] {
	r.importer = func(probe *bind.Probe, p *M) (bind.Importer, error) { return build(p).BindImport(probe) }

	return r
}

// bootTransfers resolves the resource's export and import, and refuses an
// import column that no field of form writes.
func (r *Resource[M, U]) bootTransfers(probe *bind.Probe, p *M, form bind.Form) []error {
	var problems []error
	if r.exporter != nil {
		exporter, err := r.exporter(probe, p)
		if err != nil {
			problems = append(problems, fmt.Errorf("its export: %w", err))
		}
		r.export = &exporter
	}
	if r.importer == nil {
		return problems
	}
	importer, err := r.importer(probe, p)
	if err != nil {
		problems = append(problems, fmt.Errorf("its import: %w", err))
	}
	for i, column := range importer.Columns {
		at := slices.IndexFunc(form.Inputs, func(input bind.Input) bool { return input.Field.Column == column.Name })
		if at < 0 {
			problems = append(problems, fmt.Errorf("its import writes %s through the form, which has no field for it: add one", column.Name))
			continue
		}
		if column.Label == "" {
			importer.Columns[i].Label = form.Inputs[at].Label
		}
		if column.Related == nil {
			importer.Columns[i].Type = form.Inputs[at].WireType()
		}
	}
	r.imports = &importer

	return problems
}

// bindTransfer gives a built-in Export or Import its policy's check, and
// refuses one of a resource without an export or an import.
func (r *Resource[M, U]) bindTransfer(action *bind.Action) string {
	switch action.Builtin {
	case bind.BuiltinExport:
		if r.exporter == nil {
			return "but the resource has no export: give it one with Export"
		}
		action.Authorize = func(ctx context.Context, _ any) error { return r.authorizeExport(ctx) }
	case bind.BuiltinImport:
		if r.importer == nil {
			return "but the resource has no import: give it one with Import"
		}
		action.Authorize = func(ctx context.Context, _ any) error { return r.authorizeImport(ctx) }
	}

	return ""
}

// defaultTransfers returns the actions that place shows by default beside
// its own: the list's header shows the import and the export that the
// resource has, unless the toolbar shows them.
func (r *Resource[M, U]) defaultTransfers(place actionPlace) []bind.ActionItem {
	if place != placeIndexHeader {
		return nil
	}
	var items []bind.ActionItem
	toolbar := bind.Actions(r.actions.bound[placeToolbar])
	for _, builtin := range []bind.Builtin{bind.BuiltinImport, bind.BuiltinExport} {
		if builtin == bind.BuiltinImport && r.importer == nil || builtin == bind.BuiltinExport && r.exporter == nil ||
			slices.ContainsFunc(toolbar, func(action *bind.Action) bool { return action.Builtin == builtin }) {
			continue
		}
		action := bind.NewBuiltinAction(builtin, bind.ActionPage)
		r.bindTransfer(action)
		items = append(items, bind.ActionItem{Action: action})
	}

	return items
}

// declareTransfers adds the export, with the columns of the table that the
// user sees, and the import to declared.
func (r *Resource[M, U]) declareTransfers(declared *schema.Resource, withheld []string) {
	if r.export != nil {
		exporter := r.export.Schema(r.sheet(declared.Table, withheld))
		declared.Table.Exporter = &exporter
	}
	if r.imports != nil {
		importer := r.imports.Schema()
		declared.Table.Importer = &importer
	}
}

// sheet returns the columns that the export may write of table, the table
// that the user sees.
func (r *Resource[M, U]) sheet(table schema.Table, withheld []string) bind.Sheet {
	return bind.NewSheet(table.Columns, r.export.Columns, !r.export.Unselected, withheld)
}

// authorizeExport returns nil when the user may export the list: list it,
// and export it when the policy says who may.
func (r *Resource[M, U]) authorizeExport(ctx context.Context) error {
	if err := r.AuthorizeViewAny(ctx); err != nil {
		return err
	}

	return authorizeWith(ctx, grantedWith(ctx, r.ability("export", false), r.policy.Export))
}

// authorizeImport returns nil when the user may import records: by the
// policy's Import, else its Create, or its ViewAny for an import that only
// updates records.
func (r *Resource[M, U]) authorizeImport(ctx context.Context) error {
	switch {
	case r.policy.Import != nil:
		return authorizeWith(ctx, grantedWith(ctx, r.ability("import", false), r.policy.Import))
	case r.imports != nil && r.imports.UpdateOnly:
		return r.AuthorizeViewAny(ctx)
	}

	return r.AuthorizeCreate(ctx)
}

// authorizeTransfer returns nil when the user may run builtin, the export
// or the import.
func (r *Resource[M, U]) authorizeTransfer(ctx context.Context, builtin bind.Builtin) error {
	if builtin == bind.BuiltinImport {
		return r.authorizeImport(ctx)
	}

	return r.authorizeExport(ctx)
}

// transfers is a resource that exports and imports its records, whose
// routes the panel registers.
type transfers[U auth.Authenticatable] interface {
	storeExport(p *Panel[U], req *web.Request) *web.Response
	streamExport(p *Panel[U], req *web.Request) *web.Response
	downloadExport(p *Panel[U], req *web.Request) *web.Response
	planExport(ctx context.Context, p *Panel[U], export *queuedExport) error
	writeExportRange(ctx context.Context, p *Panel[U], export *queuedExport, index int) error
	finishExport(ctx context.Context, p *Panel[U], export *queuedExport) error
	importExample(p *Panel[U], req *web.Request) *web.Response
	storeImport(p *Panel[U], req *web.Request) *web.Response
	importFailures(p *Panel[U], req *web.Request) *web.Response
	importChunk(ctx context.Context, p *Panel[U], run *queuedImport, chunk int) error
	importOne(ctx context.Context, p *Panel[U], at origin, headers, cells []string, mapping map[string]*string) (bool, string, error)
	finishImport(ctx context.Context, p *Panel[U], run *queuedImport) error
}

// transferRoutes registers the routes of a resource's export and import:
// POST exports, the signed stream of a streamed export, a queued export's
// file, the import's example, POST imports and an import's failed rows.
func (p *Panel[U]) transferRoutes(route *routing.Router, pages *resourcePages[U]) {
	resource := pages.resource
	_, ok := resource.(transfers[U])
	if !ok {
		p.recordPageRoutes(route, pages, nil)
		return
	}
	handle := pages.transferHandler(false)
	route.Name(exportsRoute + ".").Group(func(route *routing.Router) {
		route.Post("/exports", pages.refusingReadOnly(string(bind.BuiltinExport), handle(transfers[U].storeExport))).Name("store")
		route.Get("/exports/streams/{token}", handle(transfers[U].streamExport)).Name("stream")
	})
	p.recordPageRoutes(route, pages, handle(transfers[U].downloadExport))
	route.Name(importsRoute + ".").Group(func(route *routing.Router) {
		route.Get("/imports/example", handle(transfers[U].importExample)).Name("example")
		p.importRoute(route.Post("/imports", handle(transfers[U].storeImport)).Name("store"), resource)
		route.Get("/imports/{import}/failures", handle(transfers[U].importFailures)).Name("failures")
	})
}

// The names of an export's and an import's routes under their resource's,
// as exports.store.
const (
	exportsRoute = "exports"
	importsRoute = "imports"
)

// importRoute lets the import's route take a file as large as the
// resource's import reads.
func (p *Panel[U]) importRoute(route *routing.Route, resource AnyResource) {
	if limited, ok := resource.(interface{ importBytes() int64 }); ok && limited.importBytes() > 0 {
		route.Limits(web.Limits{Uploads: limited.importBytes() + 1<<20})
	}
}

// notifiedTransfers returns the resource's work that tells its user how it
// went in a database notification: an import, an export that may run over a
// queue, and each queued action.
func (r *Resource[M, U]) notifiedTransfers() []string {
	var transfers []string
	if r.export != nil && r.export.CanQueue() {
		transfers = append(transfers, "its export is queued, or writes a file that doesn't stream, whose link a database notification sends")
	}
	if r.imports != nil {
		transfers = append(transfers, "its import tells its user how it went in a database notification")
	}
	for _, name := range r.queuedActions() {
		transfers = append(transfers, "its "+name+" action runs on the queue and tells its user how it went in a database notification")
	}

	return transfers
}

// hasTransfers reports whether the resource, or one of its relation
// managers, exports or imports records.
func (r *Resource[M, U]) hasTransfers() bool {
	return r.exporter != nil || r.importer != nil ||
		slices.ContainsFunc(r.managers, func(entry registeredManager) bool { return entry.manager.hasTransfers() })
}

func (r *Resource[M, U]) importBytes() int64 {
	if r.imports == nil {
		return 0
	}

	return r.imports.MaxBytes
}

// registerTransfers registers the panel for the jobs of its background work
// to find, the jobs of the queued actions' runs, and those of the queued
// exports and the imports' workflow when a resource exports or imports.
func (p *Panel[U]) registerTransfers(app *laravel.Registrar) {
	p.remember(app.Config())
	app.Jobs(queuedRunChunk[U]{}, queuedRunFinished[U]{}, queuedRunFinish[U]{})
	if !slices.ContainsFunc(p.resources, func(resource AnyResource) bool {
		moves, ok := resource.(interface{ hasTransfers() bool })
		return ok && moves.hasTransfers()
	}) {
		return
	}
	app.Jobs(exportPlan[U]{}, exportRange[U]{}, exportDone[U]{}, exportFinish[U]{}, importChunk[U]{}, importBatchFinished{})
	app.Workflows(importWorkflow[U]{})
}

// panels holds each application's panels, by its configuration and the
// panel's ID, for the jobs of the queued exports and imports, which find
// their panel by the application they run in.
var panels sync.Map

type panelEntry struct {
	app weak.Pointer[config.Config]
	id  string
}

// remember records p as a panel of the application whose configuration is
// app, until the application is gone.
func (p *Panel[U]) remember(app *config.Config) {
	key := panelEntry{app: weak.Make(app), id: p.id}
	if _, loaded := panels.Swap(key, p); !loaded {
		runtime.AddCleanup(app, func(key panelEntry) { panels.Delete(key) }, key)
	}
}

// registeredPanel returns the panel whose ID is id in the application of
// ctx, whatever its users.
func registeredPanel(ctx context.Context, id string) (any, error) {
	found, ok := panels.Load(panelEntry{app: weak.Make(config.From(ctx)), id: id})
	if !ok {
		return nil, fmt.Errorf("halogen: the application has no %s panel", id)
	}

	return found, nil
}

// panelFor returns the panel whose ID is id in the application of ctx.
func panelFor[U auth.Authenticatable](ctx context.Context, id string) (*Panel[U], error) {
	found, err := registeredPanel(ctx, id)
	if err != nil {
		return nil, err
	}
	p, ok := found.(*Panel[U])
	if !ok {
		return nil, fmt.Errorf("halogen: the %s panel's users aren't %s", id, reflect.TypeFor[U]())
	}

	return p, nil
}

// transferRoute returns the name of the route of verb, such as
// exports.show, of the list or the relation manager that the run started
// from.
func (p *Panel[U]) transferRoute(at origin, verb string) string {
	if at.Relation != "" {
		verb = "relations." + verb
	}

	return p.routeName(at.Resource, verb)
}

func (p *Panel[U]) panelID() string { return p.id }

// managerTransfers returns the records' resource of the relation manager
// that at names, before it is bound to its owner record, which tells where
// the manager's export and import keep their files.
func (p *Panel[U]) managerTransfers(at origin) (transfers[U], bool) {
	pages := &resourcePages[U]{panel: p, resource: p.transferResource(at)}
	if pages.resource == nil {
		return nil, false
	}
	found := slices.IndexFunc(pages.registeredManagers(), func(entry registeredManager) bool { return entry.manager.name() == at.Relation })
	if found < 0 {
		return nil, false
	}
	manager := pages.registeredManagers()[found].manager
	related, ok := p.resourceOf(manager.relatedModel())
	if !ok {
		return nil, false
	}
	resource, ok := manager.unbound(related).(transfers[U])

	return resource, ok
}

// managedTransfers returns the records' resource of the owner's relation
// manager named relation, bound to the owner record of the request's
// record as the owner's edit page binds it, for its export and import.
func (pg *resourcePages[U]) managedTransfers(r *web.Request, relation string) (transfers[U], error) {
	mp, err := pg.bindManagerNamed(r, relation, recordEdit)
	if err != nil {
		return nil, err
	}
	resource, ok := mp.resource.(interface {
		transfers[U]
		placeTransfers(at origin)
	})
	if !ok {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	at := resourceOrigin(r, pg.panel, pg.resource)
	at.Record, at.Relation = r.PathValue("record"), relation
	resource.placeTransfers(at)

	return resource, nil
}

// placeTransfers records where the relation manager that r's records are
// bound to sits, which its export's and import's routes and files name.
func (r *Resource[M, U]) placeTransfers(at origin) {
	r.relation.at = at
}

// relationTransferRoutes registers the routes of the export and the import
// of each relation manager of pages' resource under
// {record}/relations/{relation}, as transferRoutes does a resource's.
func (p *Panel[U]) relationTransferRoutes(route *routing.Router, pages *resourcePages[U]) {
	handle := pages.transferHandler(true)
	route.Name(exportsRoute + ".").Group(func(route *routing.Router) {
		route.Post("/exports", handle(transfers[U].storeExport)).Name("store")
		route.Get("/exports/streams/{token}", handle(transfers[U].streamExport)).Name("stream")
		route.Get("/{exports}/{file}", handle(transfers[U].downloadExport)).Name("show").Where("exports", routing.In("exports"))
	})
	route.Name(importsRoute + ".").Group(func(route *routing.Router) {
		route.Get("/imports/example", handle(transfers[U].importExample)).Name("example")
		store := route.Post("/imports", handle(transfers[U].storeImport)).Name("store")
		var largest int64
		for _, entry := range pages.registeredManagers() {
			if related, ok := p.resourceOf(entry.manager.relatedModel()); ok {
				if limited, ok := entry.manager.unbound(related).(interface{ importBytes() int64 }); ok {
					largest = max(largest, limited.importBytes())
				}
			}
		}
		if largest > 0 {
			store.Limits(web.Limits{Uploads: largest + 1<<20})
		}
		route.Get("/imports/{import}/failures", handle(transfers[U].importFailures)).Name("failures")
	})
}

// builtRequest wraps request, which Halogen builds on a context of the
// application's, such as a job's, as the request that the resource's reads
// and writes take. Its context stays the application's, where
// web.NewRequest's carries a bare kernel's, whose services shadow it.
func builtRequest(request *http.Request) *web.Request {
	return web.NewRequest(request).WithContext(request.Context())
}
