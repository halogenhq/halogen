package halogen

import (
	"cmp"
	"context"
	"database/sql"
	"fmt"
	"net/http"
	"reflect"
	"runtime"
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
	report := doctor.Report{Findings: findings, Resources: []doctor.Resource{}}
	for _, resource := range p.resources {
		checked := doctor.Resource{Slug: resource.Labels().Slug, Policy: []doctor.Policy{}, Findings: []string{}}
		if inspected, ok := resource.(interface {
			inspect(ctx context.Context) (doctor.Inspection, []doctor.Policy, error)
		}); ok {
			inspection, policy, err := inspected.inspect(ctx)
			if err != nil {
				return doctor.Report{}, err
			}
			checked.Policy = policy
			checked.Findings = append(checked.Findings, inspection.Findings()...)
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
		findings = append(findings, doctor.SavedViews(ctx, p.savedViews)...)
	}
	if err := probeFilesDisk(ctx, p.files()); err != nil {
		findings = append(findings, fmt.Sprintf("The panel's files disk `%s` can't be written to: %v", cmp.Or(p.filesDisk, cfg.Filesystems.Default), err))
	}

	return findings, nil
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

// inspect returns what halogen:doctor reads of the resource: its model's
// table as the database on ctx has it, how the resource reads the table, and
// the policy function that decides each ability.
func (r *Resource[M, U]) inspect(ctx context.Context) (doctor.Inspection, []doctor.Policy, error) {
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
		return doctor.Inspection{}, nil, err
	}

	return inspection, r.policyFunctions(), nil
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
