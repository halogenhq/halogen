package halogen

import (
	"cmp"
	"context"
	"database/sql"
	"fmt"
	"log/slog"
	"reflect"
	"runtime/debug"
	"slices"
	"strings"

	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/doctor"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/inspection"
	"halogenhq.dev/halogen/schema"
)

// The minor of Laravel that this minor of Halogen runs on, as go.mod requires it.
const laravelMinor = "v0.7"

// ID returns the panel's ID, such as admin.
func (p *Panel[U]) ID() string {
	return p.engine.id
}

func (p *panel) ID() string {
	return p.id
}

func (p *panel) UserType() reflect.Type {
	return p.users.Type()
}

// Checkup checks each of the panel's resources against its model's table,
// as the database on ctx has it, with the policy function that decides each
// of its abilities, and the panel against the defaults that are unsafe
// outside local development: what halogen:doctor reports.
func (p *panel) Checkup(ctx context.Context) (doctor.Report, error) {
	report, err := p.checkup(ctx, true)
	if err != nil {
		return doctor.Report{}, err
	}
	for _, problem := range p.languages.translator.Misfilled(ctx) {
		report.Findings = append(report.Findings, doctor.Advice(problem))
	}
	report.Contrast = p.hardToRead(ctx)
	report.Untranslated, err = p.untranslated(ctx)

	return report, err
}

// Without counts, the report lacks what only the rows of a table tell, none of which keeps the panel from serving.
func (p *panel) checkup(ctx context.Context, counts bool) (doctor.Report, error) {
	findings, err := p.doctorFindings(ctx, counts)
	if err != nil {
		return doctor.Report{}, err
	}
	report := doctor.Report{Findings: findings, Plugins: p.pluginReports(), Themes: p.themeReports(), IconSets: p.iconSetReports(), Resources: []doctor.Resource{}}
	for _, resource := range p.resources {
		inspected, err := resource.inspect(ctx, counts)
		if err != nil {
			return doctor.Report{}, err
		}
		report.Resources = append(report.Resources, inspected)
	}

	return report, nil
}

func (p *panel) doctorFindings(ctx context.Context, counts bool) ([]doctor.Finding, error) {
	cfg := config.From(ctx)
	findings := []doctor.Finding{}
	isDevelopment := cfg.App.Env == config.Local || cfg.App.Env == config.Testing
	if !p.encryptHistory {
		findings = append(findings, doctor.Choice("WithoutHistoryEncryption lets a browser's history restore the pages a user saw after they log out."))
	}
	if p.allowsPublicFilesDisk {
		findings = append(findings, doctor.Choice("AllowPublicFilesDisk lets anyone with a link download the uploads, exports, failed import rows and actions' files."))
	}
	if version := builtVersion("go.laravel.com"); version != "" && !strings.HasPrefix(version, laravelMinor+".") {
		findings = append(findings, doctor.Advice(fmt.Sprintf("The application is built with Laravel %s, while its Halogen runs on Laravel %s: upgrade the two together.", strings.TrimPrefix(version, "v"), strings.TrimPrefix(laravelMinor, "v"))))
	}
	if !isDevelopment {
		findings = append(findings, p.productionFindings(ctx)...)
	}
	if connection, ok := cfg.Queue.Connections[cfg.Queue.Default]; ok && connection.Driver == "sync" && !isDevelopment {
		findings = append(findings, doctor.Advice(fmt.Sprintf("The default queue `%s` is `sync`, so queued actions, exports, imports and notifications run inside the request.", cfg.Queue.Default)))
	}
	if cfg.Session.Driver == "cookie" && !isDevelopment {
		findings = append(findings, doctor.Advice("The sessions live in a cookie, which browsers keep only up to 4 KB, so what a write flashes can be lost, such as a conflict's values: set `SESSION_DRIVER` to a server-side store, such as `database`."))
	}
	for _, problem := range p.languages.wordless(ctx) {
		findings = append(findings, doctor.Advice(str.UpperFirst(problem.Error())+"."))
	}
	findings = append(findings, p.ssrFindings(ctx)...)
	if store := p.notifications.store; store != nil {
		exists, err := store.HasTable(ctx)
		if err != nil {
			return nil, err
		}
		if !exists {
			findings = append(findings, doctor.Blocker("The database has no table of notifications, which the bell reads: run `halogen:install --notifications` and migrate."))
		}
	}
	if p.notifications.others != nil {
		findings = append(findings, p.bellFinding())
	}
	findings = append(findings, p.credentialFindings(ctx)...)
	findings = append(findings, p.activityFindings(ctx)...)
	findings = append(findings, p.discussionFindings(ctx)...)
	if p.savedViews != nil {
		findings = append(findings, tableFinding(ctx, p.savedViews.HasTable, "saved views", "the lists' Views menus read", "saved-views")...)
	}
	if p.dashboardLayouts != nil {
		findings = append(findings, tableFinding(ctx, p.dashboardLayouts.HasTable, "dashboard layouts", "the dashboards read each user's layout from", "dashboard-layouts")...)
	}
	if p.ai.providerProblem != nil {
		findings = append(findings, doctor.Advice(p.ai.providerProblem.Error()+"."))
	}
	if p.isClosedToAI() {
		findings = append(findings, doctor.Advice("Every resource of the panel is closed to AI, so the assistant and MCP clients read no record: return `ai.NewReadAccess()` from the `AI` of each resource that they may read, or open all of them with `additions.OpenToAI()` in the panel's `ResourcesFunc`."))
	}
	if p.ai.conversations != nil {
		findings = append(findings, tableFinding(ctx, p.ai.conversations.HasTable, "conversations", "the assistant keeps each user's messages in", "assistant")...)
	}
	if p.ai.screens != nil {
		findings = append(findings, tableFinding(ctx, p.ai.screens.HasTable, "screens", "the assistant's saved screens are kept in", "assistant")...)
	}
	findings = append(findings, p.searchFindings(ctx)...)
	findings = append(findings, p.importFindings(ctx)...)
	if err := probeFilesDisk(ctx, p.files()); err != nil {
		findings = append(findings, failedFinding(ctx, fmt.Sprintf("The panel's files disk `%s` can't be written to", cmp.Or(p.filesDisk, cfg.Filesystems.Default)), err))
	}

	return findings, nil
}

func (p *panel) productionFindings(ctx context.Context) []doctor.Finding {
	cfg := config.From(ctx)
	var findings []doctor.Finding
	if cfg.App.Debug {
		findings = append(findings, doctor.Advice("`APP_DEBUG` is on, so an error shows its details to whoever meets it: set it to `false`."))
	}
	if cfg.Cache.Store == "discard" {
		findings = append(findings, doctor.Advice("The default cache store `discard` keeps nothing, so no login is throttled, and a queued action says that it didn't run: set `CACHE_STORE` to a store that the servers share, such as `database`."))
	}
	if p.sendsMail() && cfg.Mail.Mailer == "log" {
		findings = append(findings, doctor.Advice("The default mailer `log` sends nothing, so nobody gets the panel's emails: set `MAIL_MAILER` to one that delivers."))
	}
	if (p.ai.mcp != nil || p.ai.oauth != nil) && !strings.HasPrefix(cfg.App.URL, "https://") {
		findings = append(findings, doctor.Advice(fmt.Sprintf("`APP_URL` is `%s`, and apps connect to the panel's servers at that address alone: set it to the public one, with `https`.", cfg.App.URL)))
	}

	if p.broadcasting.enabled && !p.broadcasting.isConnected() {
		findings = append(findings, doctor.Advice(fmt.Sprintf("`Broadcasting` is on, and the default broadcast connection `%s` names no Reverb server, so lists poll and no page gets a broadcast notification: set `BROADCAST_CONNECTION=reverb` and the `REVERB_*` settings.", cfg.Broadcasting.Connection)))
	}

	return findings
}

func (p *panel) sendsMail() bool {
	emailsCodes := p.mfa != nil && p.mfa.BindMultiFactorAuthentication().Email != nil

	return len(p.discussions.mailed) > 0 || p.passwordReset || p.account.emailVerification || p.accounts.EmailChangeVerification || emailsCodes
}

// Whether the panel has an assistant or an MCP server that opens no action, and resources that all stay closed to it.
func (p *panel) isClosedToAI() bool {
	reachesNothing := p.ai.assistant != nil && len(p.ai.assistant.Actions) == 0 || p.ai.mcp != nil && len(p.ai.mcp.Actions) == 0

	return reachesNothing && len(p.resources) > 0 && !slices.ContainsFunc(p.resources, func(resource *resource) bool {
		return resource.exposure(p, bind.InterfaceAI).IsOpen()
	})
}

func (p *panel) bellFinding() doctor.Finding {
	return doctor.Advice(fmt.Sprintf("The %s panel's notification bell is off: its store keeps the notifications of %s by key alone, and the panel's users are %s, so one would read the other's. Take DatabaseNotifications out of the panel, or give both panels one user type.", p.id, p.notifications.others, p.users.Type()))
}

// An error may hold a connection's values, which only the log keeps.
func failedFinding(ctx context.Context, what string, err error) doctor.Finding {
	slog.WarnContext(ctx, what, "error", err)

	return doctor.Blocker(what + ": the application's log has the error.")
}

type schemaVersioned interface {
	Schema() int
}

func (p *panel) pluginReports() []doctor.Plugin {
	modules := builtModules()
	plugins := []doctor.Plugin{}
	for _, plugin := range p.checks.plugins {
		report := doctor.Plugin{ID: plugin.id, Name: plugin.name, AssetModules: []doctor.AssetModule{}, Settings: "none"}
		if value, ok := plugin.value.(schemaVersioned); ok {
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

func (p *panel) themeReports() []doctor.Theme {
	themes := []doctor.Theme{}
	for _, theme := range p.presets {
		themes = append(themes, doctor.Theme{ID: theme.id, Contract: theme.contract})
	}

	return themes
}

func (p *panel) iconSetReports() []doctor.IconSet {
	sets := []doctor.IconSet{}
	for _, set := range p.look.iconSets {
		sets = append(sets, doctor.IconSet{ID: set.id})
	}

	return sets
}

func builtModules() []*debug.Module {
	info, ok := debug.ReadBuildInfo()
	if !ok {
		return nil
	}

	return append([]*debug.Module{&info.Main}, info.Deps...)
}

// The version of the module at path that the binary holds, or nothing for a directory's or one that the build didn't record.
func builtVersion(path string) string {
	for _, module := range builtModules() {
		if module.Path != path {
			continue
		}
		if module.Replace != nil {
			return module.Replace.Version
		}

		return module.Version
	}

	return ""
}

// The longest prefix of the type's package wins, since a module may hold another.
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

// Laravel Go keeps workflows in the database with WORKFLOW_STORE=database, or with no store outside the tests.
func (p *panel) importFindings(ctx context.Context) []doctor.Finding {
	var imports []string
	for _, resource := range p.resources {
		imports = append(imports, resource.doctorImports()...)
	}
	if len(imports) == 0 {
		return nil
	}
	var findings []doctor.Finding
	exists, err := db.From(ctx).Schema().HasTable(ctx, importedRowsTable)
	switch {
	case err != nil:
		findings = append(findings, failedFinding(ctx, "The imported_rows table can't be read", err))
	case !exists:
		findings = append(findings, doctor.Blocker(fmt.Sprintf("The database has no imported_rows table, which %s records its written rows in: run `halogen:install --imports` and migrate.", imports[0])))
	}
	cfg := config.From(ctx)
	if store := cfg.Workflow.Store; store != "database" && (store != "" || cfg.App.Env == config.Testing) {
		return findings
	}
	workflow := ctx
	if name := cfg.Workflow.Connection; name != "" {
		if _, ok := cfg.Database.Connections[name]; !ok {
			return append(findings, doctor.Blocker(fmt.Sprintf("DB_WORKFLOW_CONNECTION names %s, which isn't a connection of the application's.", name)))
		}
		workflow = db.Connection(ctx, name)
	}
	// workflow.CreateTables names its tables only in its documentation, as
	// the package keeps them unexported.
	for _, table := range []string{"workflow_runs", "workflow_steps", "workflow_waits", "workflow_resumes", "workflow_attributes"} {
		exists, err := db.From(workflow).Schema().HasTable(workflow, table)
		switch {
		case err != nil:
			findings = append(findings, failedFinding(ctx, fmt.Sprintf("The `%s` table can't be read", table), err))
		case !exists:
			findings = append(findings, doctor.Blocker(fmt.Sprintf("The database has no `%s` table, which the imports' workflow runs in: run `halogen:install --imports` and migrate.", table)))
		}
	}

	return findings
}

// PostgreSQL's unaccent extension, which a search that leaves accents aside calls.
func (p *panel) searchFindings(ctx context.Context) []doctor.Finding {
	at := slices.IndexFunc(p.resources, (*resource).searchesWithoutAccents)
	if at < 0 || db.From(ctx).Dialect() != db.Postgres {
		return nil
	}
	// False too where the extension lies in a schema outside the connection's search path.
	exists, err := db.SelectOne[bool](ctx, "select to_regprocedure('unaccent(text)') is not null")
	switch {
	case err != nil:
		return []doctor.Finding{failedFinding(ctx, "PostgreSQL's extensions can't be read", err)}
	case !exists:
		return []doctor.Finding{doctor.Advice(fmt.Sprintf("The search of the `%s` list needs PostgreSQL's `unaccent` extension, which the database lacks: run `CREATE EXTENSION unaccent` in a migration, or ask whoever runs the database to. If it is there in another schema, add that schema to the connection's `search_path`.", p.resources[at].Labels().Slug))}
	}

	return nil
}

func (r *resource) searchesWithoutAccents() bool {
	list := r.resolved.list
	// An engine searches nothing in the database, and the application's own function folds the text of a trigram index.
	if !r.records.inDatabase() || list.SearchMode == schema.SearchModeEngine || list.SearchMode == schema.SearchModeTrigram {
		return false
	}

	return slices.ContainsFunc(list.Searchable, func(column string) bool { return !slices.Contains(list.Exact, column) })
}

func (r *resource) doctorImports() []string {
	var imports []string
	slug := r.Labels().Slug
	if r.importer != nil {
		imports = append(imports, fmt.Sprintf("the `%s` import", slug))
	}
	for _, entry := range r.relationManagers() {
		if entry.manager.importsRecords() {
			imports = append(imports, fmt.Sprintf("the import of the `%s` resource's `%s` relation manager", slug, entry.manager.name()))
		}
	}

	return imports
}

func (m *relationManager) importsRecords() bool {
	return m.declared.importer != nil
}

func probeFilesDisk(ctx context.Context, disk files.Storage) error {
	path := files.TemporaryDirectory + "/doctor-probe"
	if err := disk.Use(ctx).Put(ctx, path, nil); err != nil {
		return err
	}

	return disk.Use(ctx).Delete(ctx, path)
}

// A field that implements it reads the database's value itself, NULL included.
var scannerType = reflect.TypeFor[sql.Scanner]()

func (r *resource) inspect(ctx context.Context, counts bool) (doctor.Resource, error) {
	report := doctor.Resource{Slug: r.Labels().Slug, Policy: r.policyFunctions(), Findings: []doctor.Finding{}}
	if !r.records.inDatabase() {
		if store := r.stored(); store != nil && store.unlikeExister != "" {
			report.Findings = append(report.Findings, doctor.Choice(fmt.Sprintf("Its store %s has %s. One that your own code calls may stay.", store.name, store.unlikeExister)))
		}
		return report, nil
	}
	t := r.model.Type()
	var inspection inspection.Resource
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
	inspection.MorphKeys = slices.DeleteFunc(bind.MorphToKeys(t), func(key []string) bool { return !own(key[0]) || !own(key[1]) })
	if r.resolved.ownerField != nil {
		inspection.TenantKey = r.resolved.ownerField.Column
	} else if r.nested != nil {
		// A nested resource's list keeps to its parent record's, as a
		// tenant-owned one's to its tenant's.
		inspection.TenantKey = r.nested.foreignKey
	}
	for _, input := range r.resolved.inputs {
		if own(input.Field.Column) && !slices.Contains(inspection.Written, input.Field.Column) {
			inspection.Written = append(inspection.Written, input.Field.Column)
		}
		if input.Unique && input.UniqueWhere == nil && !slices.Contains(inspection.Unique, input.Field.Column) {
			inspection.Unique = append(inspection.Unique, input.Field.Column)
		}
		isWritten := func(operation schema.Operation) bool {
			return !slices.Contains(input.Unwritten, operation) && !slices.Contains(input.ReadOnlyOn, operation)
		}
		if input.AnyLength && (isWritten(schema.OperationCreate) || isWritten(schema.OperationEdit)) {
			inspection.AnyLength = append(inspection.AnyLength, input.Field.Column)
		}
	}
	sorted := slices.Clone(r.resolved.list.Sortable)
	if sort := r.resolved.list.Schema.DefaultSort; sort != nil {
		sorted = append(sorted, sort.Column)
	}
	// A translatable column sorts by a locale's text, which no index on the column holds.
	for _, column := range sorted {
		if own(column) && !slices.Contains(r.resolved.list.Translatable, column) && !slices.Contains(inspection.Sorted, column) {
			inspection.Sorted = append(inspection.Sorted, column)
		}
	}
	if r.resolved.list.SearchMode == "" {
		inspection.Searched = slices.DeleteFunc(slices.Clone(r.resolved.list.Searchable), func(column string) bool { return !own(column) })
	}
	inspection.Counted = !r.resolved.list.Cursor && !r.resolved.list.Simple && r.resolved.list.CountLimit == 0
	inspection.WholeRecords = r.wholeRecords
	order, err := r.resolved.list.DefaultOrder(ctx, r.resolved.keyColumn, r.trash.column)
	if err != nil {
		return report, err
	}
	var scope []string
	if inspection.TenantKey != "" {
		scope = []string{inspection.TenantKey}
	}
	inspection.OrderIndex = order.MissingIndex(scope)
	if err := inspection.Read(ctx, bind.TableOf(t)); err != nil {
		return report, err
	}
	report.Findings = append(report.Findings, inspection.Findings()...)
	if counts {
		report.Growth, err = inspection.Growth(ctx)
	}

	return report, err
}

// The View page asks Update unless the policy sets View, as Rust's doctor names it.
func (r *resource) policyFunctions() []doctor.Policy {
	functions := r.policy.functions
	view := "view"
	if r.policy.view == nil {
		view = "update"
	}
	abilities := []struct {
		name, method string
		asked        bool
	}{
		{"view_any", "view_any", true},
		{"create", "create", true},
		{"view", view, true},
		{"update", "update", true},
		{"delete", "delete", true},
		{"restore", "restore", r.hasSoftDeletes()},
		{"force_delete", "force_delete", r.hasSoftDeletes()},
		{"export", "export", r.resolved.export != nil},
		{"import", "import", r.resolved.imports != nil},
		{"reorder", "reorder", r.resolved.list.Reorder != nil},
	}
	policy := []doctor.Policy{}
	for _, ability := range abilities {
		if ability.asked && !reflect.ValueOf(functions[ability.method]).IsNil() {
			policy = append(policy, doctor.Policy{Ability: ability.name, Method: r.abilityName(ability.method)})
		}
	}

	return policy
}
