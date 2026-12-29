# Boot and registration

Paths start at `go/` unless they name another directory.

`Panel.Resources` takes `PanelResource[U]`. In `resource_contract.go`, `declared()` identifies the declaration and `panelResource(*Panel[U]) *resource` returns its engine. The private method makes the panel's user type part of the constraint. A resource for another user fails to compile. `PanelPage` and `DashboardPage` also use `declared()` and embed the bindings for navigation.

Build a model resource through `Typed[U].NewResource[M]()`. For data outside a model's table, pass a `TableSource` and a key function to `NewStoreResource`. Add capabilities as the store supports them, such as `StoreFinder`, `StoreCreator`, `StoreUpdater`, `StoreDeleter` and `StoreVersioner`. Reject a registration that offers a page its store can't serve.

## Declaration and resolution

Keep the host's settings on `resource` in `resource.go`. Put what boot derives from them in `resolution`. Read it through `r.resolved`. To decide where a field belongs, consider a clone whose host changes its form before registering it.

| Setting                                    | What boot produces                                                                             |
| ------------------------------------------ | ---------------------------------------------------------------------------------------------- |
| Model, title, version, ownership and rules | Key and route key columns, title column, version and owner fields and column rules             |
| Form and infolist callbacks                | Inputs, adjustments, disabled state, step hooks and entries                                    |
| `r.table`                                  | The bound table in `r.resolved.list` and its index columns                                     |
| `r.actions`, a `placedActions`             | The `boundActions` in `r.resolved.actions`. Read `bound` by place and `form` for form actions. |
| Access, transfers, lenses and selects      | Exposures, exporter, importer, lens lists and the related resources for option creation        |

Keep the policy, lifecycle hooks and original callbacks intact. In `placedActions`, `declared` holds items by place and `set` records which places the host configured. An explicitly empty list can suppress defaults.

`boot` caches both `booted` and `bootErr` on the resolution. `bootProblems` binds the declaration. When it succeeds, `bootLenses` builds the other lists. The panel checks relationships across the resources that booted and prepares the select forms. Read `r.resolved.stepHooks` when validating a step. Use `r.resolved.declared` for the resulting `schema.Resource` and `r.resolved.revision` for its schema key. Keep every viewer's decisions out of this shared state.

## Copies of a resource

Choose the copy by whether it will boot.

- **Another registration.** `Resource.Clone` copies the engine, records the original through `registered()`, assigns `clone.resolved = resolution{}` and clips the managers and rules slices. Apply the clone's settings before its own boot. `StoreResource.Clone` delegates to the same operation. A derived field in `resolution` starts empty even when the source has booted.
- **A relation manager's boot.** In `relationManager.boot` take the related resource's policy, query and ownership settings. Copy only `parentKeys` from its resolution into `inner.resolved`. Bind the manager's own form and list.
- **A request under a parent.** Retain the booted resolution. `resource_nested.go` adjusts navigation on the copy. `relationManager.bind` attaches an owner to a manager's copy.
- **A select's create form.** In `option_form.go`, `creatingWith` starts with the related resource's resolution. Replace the inputs, adjustments, disabled state, step hooks, form actions and form schema. Compute the revision again.

When adding derived data, review each place that specializes a booted copy. A form's own setting can change what another field in the resolution means.

## Panel registration

A host puts `console.New[models.User]()` and its panels in `laravel.Options.Packages`. The access argument of `halogen.NewPanel("admin", policies.ViewPanel)` returns an ability. Laravel may call `Register` several times, including during migration discovery. Each call must produce the same configuration.

`Panel.Check` and `Register` both run `check`. Registration claims the panel ID and mount, registers icons, AI settings and packages, installs plugins and checks the disks. For a panel with pages it also registers assets, listeners, views, middleware, routes and scheduled work. `WithoutUI` takes the `registerWithoutUI` path for the readiness probe, MCP and HTTP API routes.

- Use `app.Packages` for the renderer and stores implementing `laravel.Package`. Laravel registers an added package type once and honours an explicit application registration. Store panel-specific settings on the panel.
- Get the application's `registry.Panels` from `registry.For(app)` at registration and `registry.From(ctx)` in handlers, commands and jobs. Several applications can share one test process. Keep mounts, stores and plugin installations out of package variables.
- `Panels.Keep` compares stores of a type by value and reports both owners on disagreement. `Panels.Install` accepts a plugin ID once. The plugin's `Install` can register packages on the registrar it receives.
- A single-value setter calls `p.engine.checks.sets("X")` to detect a plugin overwriting another choice. Reserve settings that relax protections or send application data elsewhere for the host with `hostOnly`. See `Assistant`.
- Save setter errors with `p.engine.checks.problem`. Join them and binding failures with `errors.Join`. Name the panel and offending declaration and give a concrete fix, such as `Delete: policies.DeletePost`. Skip checks that require a failed resource to have booted.
- Check list access, usually `ViewAny`, and the model policy's `Create`, `Update` and `Delete`. `View` can fall back to `Update`. Require `Reorder` for a reorderable list. An omitted ability must never grant access.
- Follow `required_columns.go` for creates. Account for defaults and columns filled on create. Exclude pointers, the key, `created_at`, `updated_at` and fields tagged `db:",default"`.
