package halogen

import (
	"cmp"
	"context"
	"database/sql"
	"fmt"
	"net/http"
	"reflect"
	"runtime"
	"runtime/debug"
	"slices"
	"strings"

	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/middleware"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/doctor"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
)

// readinessThrottle bounds the readiness route, each request of which
// inspects every resource's table and counts its rows.
var readinessThrottle = middleware.ThrottlePerMinute(6).WithBucket("halogen.ready")

// ID returns the panel's ID, such as admin.
func (p *Panel[U]) ID() string {
	return p.id
}

// ReadinessRoute answers GET {path}/ready with the checks of halogen:doctor:
// 204 No Content when they find no problem, and 503 Service Unavailable when
// they find one, which only the command tells. A deploy's readiness probe
// reads it. Each request inspects every resource's table and counts its
// rows, so a probe asks seldom, and the route allows 6 requests a minute.
func (p *Panel[U]) ReadinessRoute() *Panel[U] {
	p.readiness = true

	return p
}

// readinessRoute registers the readiness route, outside the panel's stack:
// a probe has no session, and learns only whether the checks pass.
func (p *Panel[U]) readinessRoute(route *routing.Router) {
	if !p.readiness {
		return
	}
	route.Get(p.path+"/ready", p.ready).Name("halogen." + p.id + ".ready").Middleware(readinessThrottle)
}

// ready answers the readiness route.
func (p *Panel[U]) ready(r *web.Request) *web.Response {
	report, err := p.Checkup(r.Context())
	if err != nil {
		return web.Fail(err)
	}
	if report.Count() > 0 {
		return web.NoContent().WithStatus(http.StatusServiceUnavailable)
	}

	return web.NoContent()
}

// Checkup checks each of the panel's resources against its model's table,
// as the database on ctx has it, with the policy function that decides each
// of its abilities, and the panel against the defaults that are unsafe
// outside local development: what halogen:doctor reports and the readiness
// route answers with.
func (p *Panel[U]) Checkup(ctx context.Context) (doctor.Report, error) {
	findings, err := p.doctorFindings(ctx)
	if err != nil {
		return doctor.Report{}, err
	}
	report := doctor.Report{Findings: findings, Plugins: p.pluginReports(), Resources: []doctor.Resource{}}
	for _, resource := range p.resources {
		checked := doctor.Resource{Slug: resource.Labels().Slug, Policy: []doctor.Policy{}, Findings: []string{}}
		if inspected, ok := resource.(interface {
			inspect(ctx context.Context) ([]string, []doctor.Policy, error)
		}); ok {
			findings, policy, err := inspected.inspect(ctx)
			if err != nil {
				return doctor.Report{}, err
			}
			checked.Policy = policy
			checked.Findings = append(checked.Findings, findings...)
		}
		report.Resources = append(report.Resources, checked)
	}

	return report, nil
}

// doctorFindings returns the panel's defaults that are unsafe outside
// development, local and testing, missing notification or saved view tables and an unwritable files disk.
func (p *Panel[U]) doctorFindings(ctx context.Context) ([]string, error) {
	cfg := config.From(ctx)
	findings := []string{}
	isDevelopment := cfg.App.Env == config.Local || cfg.App.Env == config.Testing
	if !p.encryptHistory {
		findings = append(findings, "WithoutHistoryEncryption lets a browser's history restore the pages a user saw after they log out.")
	}
	if p.allowsPublicFilesDisk {
		findings = append(findings, "AllowPublicFilesDisk lets anyone with a link download the uploads, exports and failed import rows.")
	}
	if connection, ok := cfg.Queue.Connections[cfg.Queue.Default]; ok && connection.Driver == "sync" && !isDevelopment {
		findings = append(findings, fmt.Sprintf("The default queue `%s` is `sync`, so queued actions, exports, imports and notifications run inside the request.", cfg.Queue.Default))
	}
	if store := p.notifications.store; store != nil {
		exists, err := store.HasTable(ctx)
		if err != nil {
			return nil, err
		}
		if !exists {
			findings = append(findings, "The database has no table of notifications, which the bell reads: run its migration.")
		}
	}
	findings = append(findings, p.activityFindings(ctx)...)
	findings = append(findings, p.discussionFindings(ctx)...)
	if p.savedViews != nil {
		findings = append(findings, tableFinding(ctx, p.savedViews.HasTable, "saved views", "the lists' Views menus read")...)
	}
	findings = append(findings, p.importFindings(ctx)...)
	if err := probeFilesDisk(ctx, p.files()); err != nil {
		findings = append(findings, fmt.Sprintf("The panel's files disk `%s` can't be written to: %v", cmp.Or(p.filesDisk, cfg.Filesystems.Default), err))
	}

	return findings, nil
}

// pluginReports returns the panel's plugins, in the order they installed,
// each with the asset modules that it added and the version of its module
// that the binary records.
func (p *Panel[U]) pluginReports() []doctor.Plugin {
	modules := builtModules()
	plugins := []doctor.Plugin{}
	for _, plugin := range p.checks.plugins {
		report := doctor.Plugin{ID: plugin.id, Name: plugin.name, AssetModules: []doctor.AssetModule{}, Settings: "none"}
		if value, ok := plugin.value.(interface{ Schema() int }); ok {
			report.Schema = value.Schema()
		}
		if _, ok := plugin.value.(PluginSettings); ok {
			report.Settings = "checked"
		}
		report.Version = moduleVersion(modules, plugin.value)
		for _, module := range p.look.modules {
			if module.plugin != plugin.id {
				continue
			}
			entry := doctor.AssetModule{Module: module.name()}
			if !module.isCustomElements() {
				entry.Renderer = new(module.target.ID())
			}
			report.AssetModules = append(report.AssetModules, entry)
		}
		plugins = append(plugins, report)
	}

	return plugins
}

// builtModules returns the modules that the running binary was built from,
// its main module's first, which Go records in every binary.
func builtModules() []*debug.Module {
	info, ok := debug.ReadBuildInfo()
	if !ok {
		return nil
	}

	return append([]*debug.Module{&info.Main}, info.Deps...)
}

// moduleVersion returns the version of the module of modules whose path is
// the longest prefix of value's type's package, or nil when none is.
func moduleVersion(modules []*debug.Module, value any) *string {
	kind := reflect.TypeOf(value)
	for kind != nil && kind.Kind() == reflect.Pointer {
		kind = kind.Elem()
	}
	if kind == nil {
		return nil
	}
	// An external test package, such as app/plugins_test, is its package's
	// module's.
	pkg := strings.TrimSuffix(kind.PkgPath(), "_test")
	var found *debug.Module
	for _, module := range modules {
		if (pkg == module.Path || strings.HasPrefix(pkg, module.Path+"/")) && (found == nil || len(module.Path) > len(found.Path)) {
			found = module
		}
	}
	switch {
	case found == nil:
		return nil
	case found.Replace != nil:
		// A replace directive with a directory builds the module from that
		// directory, at no version of its own.
		if found.Replace.Version == "" {
			return new("(devel)")
		}
		return new(found.Replace.Version)
	}

	return new(found.Version)
}

// importFindings returns the tables that the panel's imports need and the
// database lacks: imported_rows, which each import records its written
// rows in, on the default connection, where the imports write, and the
// workflow tables that run the imports, when the workflow store is the
// database, as Laravel for Go chooses it: WORKFLOW_STORE=database, or no
// store outside the tests.
func (p *Panel[U]) importFindings(ctx context.Context) []string {
	var imports []string
	for _, resource := range p.resources {
		if importing, ok := resource.(interface{ doctorImports() []string }); ok {
			imports = append(imports, importing.doctorImports()...)
		}
	}
	if len(imports) == 0 {
		return nil
	}
	var findings []string
	exists, err := db.From(ctx).Schema().HasTable(ctx, importedRowsTable)
	switch {
	case err != nil:
		findings = append(findings, "The imported_rows table can't be read: "+err.Error())
	case !exists:
		findings = append(findings, fmt.Sprintf("The database has no imported_rows table, which %s records its written rows in: run `halogen:install --imports` and migrate.", imports[0]))
	}
	cfg := config.From(ctx)
	if store := cfg.Workflow.Store; store != "database" && (store != "" || cfg.App.Env == config.Testing) {
		return findings
	}
	workflow := ctx
	if name := cfg.Workflow.Connection; name != "" {
		if _, ok := cfg.Database.Connections[name]; !ok {
			return append(findings, fmt.Sprintf("DB_WORKFLOW_CONNECTION names %s, which isn't a connection of the application's.", name))
		}
		workflow = db.Connection(ctx, name)
	}
	// workflow.CreateTables names its tables only in its documentation, as
	// the package keeps them unexported.
	for _, table := range []string{"workflow_runs", "workflow_steps", "workflow_waits", "workflow_resumes", "workflow_attributes"} {
		exists, err := db.From(workflow).Schema().HasTable(workflow, table)
		switch {
		case err != nil:
			findings = append(findings, fmt.Sprintf("The `%s` table can't be read: %v", table, err))
		case !exists:
			findings = append(findings, fmt.Sprintf("The database has no `%s` table, which the imports' workflow runs in: run `halogen:install --imports` and migrate.", table))
		}
	}

	return findings
}

// doctorImports returns the resource's imports, its own and its relation
// managers', each as halogen:doctor names it.
func (r *Resource[M, U]) doctorImports() []string {
	var imports []string
	slug := r.Labels().Slug
	if r.importer != nil {
		imports = append(imports, fmt.Sprintf("the `%s` import", slug))
	}
	for _, entry := range r.relationManagers() {
		if manager, ok := entry.manager.(interface{ importsRecords() bool }); ok && manager.importsRecords() {
			imports = append(imports, fmt.Sprintf("the import of the `%s` resource's `%s` relation manager", slug, entry.manager.name()))
		}
	}

	return imports
}

// importsRecords reports whether the manager imports its related records.
func (m *RelationManager[O, R, U]) importsRecords() bool {
	return m.declared.importer != nil
}

// probeFilesDisk writes a file where uploads wait on disk, then deletes it.
func probeFilesDisk(ctx context.Context, disk files.Storage) error {
	path := files.TemporaryDirectory + "/doctor-probe"
	if err := disk.Use(ctx).Put(ctx, path, nil); err != nil {
		return err
	}

	return disk.Use(ctx).Delete(ctx, path)
}

// scannerType is database/sql's Scanner, which a field implements to read
// the database's value itself, NULL included.
var scannerType = reflect.TypeFor[sql.Scanner]()

// inspect reports the resource's table problems and policy functions.
func (r *Resource[M, U]) inspect(ctx context.Context) ([]string, []doctor.Policy, error) {
	if r.records != nil {
		return nil, r.policyFunctions(), nil
	}
	t := reflect.TypeFor[M]()
	var inspection doctor.Inspection
	for _, field := range db.Fields(t) {
		inspection.ModelColumns = append(inspection.ModelColumns, field.Column)
		switch typ := t.FieldByIndex(field.Index).Type; {
		case typ.Kind() == reflect.Pointer:
			inspection.Pointers = append(inspection.Pointers, field.Column)
		case reflect.PointerTo(typ).Implements(scannerType):
			inspection.Scanners = append(inspection.Scanners, field.Column)
		}
	}
	own := func(column string) bool { return slices.Contains(inspection.ModelColumns, column) }
	inspection.RelationKeys = slices.DeleteFunc(bind.BelongsToKeys(t), func(column string) bool { return !own(column) })
	if r.ownerField != nil {
		inspection.TenantKey = r.ownerField.Column
	} else if r.nested != nil {
		// A nested resource's list keeps to its parent record's, as a
		// tenant-owned one's to its tenant's.
		inspection.TenantKey = r.nested.foreignKey
	}
	for _, input := range r.inputs {
		if own(input.Field.Column) && !slices.Contains(inspection.Written, input.Field.Column) {
			inspection.Written = append(inspection.Written, input.Field.Column)
		}
		if input.Unique && input.UniqueWhere == nil && !slices.Contains(inspection.Unique, input.Field.Column) {
			inspection.Unique = append(inspection.Unique, input.Field.Column)
		}
	}
	sorted := slices.Clone(r.list.Sortable)
	if sort := r.list.Schema.DefaultSort; sort != nil {
		sorted = append(sorted, sort.Column)
	}
	for _, column := range sorted {
		if own(column) && !slices.Contains(inspection.Sorted, column) {
			inspection.Sorted = append(inspection.Sorted, column)
		}
	}
	inspection.Searched = slices.DeleteFunc(slices.Clone(r.list.Searchable), func(column string) bool { return !own(column) })
	inspection.Counted = !r.list.Cursor && !r.list.Simple
	inspection.WholeRecords = r.wholeRecords
	if err := inspection.Read(ctx, bind.TableOf(t)); err != nil {
		return nil, nil, err
	}

	return inspection.Findings(), r.policyFunctions(), nil
}

// policyFunctions returns the function that decides each of the resource's
// abilities, by its package and name, such as policies.ViewAnyPosts. View
// falls back to Update.
func (r *Resource[M, U]) policyFunctions() []doctor.Policy {
	view := any(r.policy.View)
	if r.policy.View == nil {
		view = r.policy.Update
	}
	abilities := []struct {
		name     string
		function any
	}{
		{"viewAny", r.policy.ViewAny}, {"create", r.policy.Create}, {"view", view}, {"update", r.policy.Update},
		{"delete", r.policy.Delete}, {"export", r.policy.Export}, {"import", r.policy.Import},
	}
	var policy []doctor.Policy
	for _, ability := range abilities {
		value := reflect.ValueOf(ability.function)
		if value.IsNil() {
			continue
		}
		name := runtime.FuncForPC(value.Pointer()).Name()
		policy = append(policy, doctor.Policy{Ability: ability.name, Function: name[strings.LastIndex(name, "/")+1:]})
	}

	return policy
}
