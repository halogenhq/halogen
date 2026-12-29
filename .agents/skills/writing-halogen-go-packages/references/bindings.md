# Probes and bindings

Paths start at `go/` unless they name another directory.

A form, table or infolist callback takes a pointer to a zero value of the model, its probe. In `form.NewTextInput(&p.Name)` the compiler checks that the field exists and its type fits. At boot `bind.Probe.Resolve` matches its address and type to a field of that exact probe. `db.Fields` supplies Laravel's column metadata, including the model's `db` tags. A pointer into a second product can pass the compiler and fail this check.

`bind.NewProbe` also allocates the record of each relationship to one, a single level deep, so a model that relates to itself ends. `Probe.Related` splits `&p.Category.Name` into the pointer to the relationship and the column. Resolve a relationship's title with `bind.ColumnIn(*relation, title)` in the constructor. For a relationship to several, take a function and read it with `bind.RelatedBy` or `bind.RelatedAllBy`, and `Check` its model once the relationship resolves. Call a host's declaration through `bind.Declared`, which turns a pointer through a record that the probe doesn't hold into a problem with its file and line.

Carry the probe with the fields that came from it. A repeater item, a block and a modal each need a probe for their own input type. `bind.ProbeOf(record)` works on a populated model, and `bind.ProbeOfNew(record)` prepares a zero one. For `form.FormData`, `Get` and `Set` use `ResolveWriteOnly` to reach a column missing from the record's JSON. For a related value with a JSON name and no column, use `ResolveRelated`.

## Sealed bindings

A builder supplies a **binding**. The package that accepts it requires a **binder**. Define both in `internal/bind/bindings.go` so the signature can mention internal types that a host can't import. A host can't implement that signature independently. Each package embeds its side under an unexported alias to keep the plumbing out of the host's API documentation.

Follow a table from the constructor to the resource.

1. `bind.TableBinder` requires `BindTable(probe *Probe, title string) (Table, error)`. The function type `bind.TableBinding` takes the same arguments. Its method calls the function. Reuse the pair across builders that produce the same kind of value.
2. In `table/table.go` declare `type tableBinding = bind.TableBinding` and embed `tableBinding` in `Table`. Implement `(*Table).bindTable`. In `table.New` allocate the builder, assign `t.tableBinding = t.bindTable` and return `t`. The method value captures the same pointer the setters receive. Initialize it on every construction path.
3. In `resource.go` use `type tableBinder = bind.TableBinder` and embed `tableBinder` in `TableSchema`. Constrain the callback result with `Resource.Table[T TableSchema]`. A host can return `*table.Table`. In `tableOver` call the promoted `BindTable(probe, title)` on that result and return any error to boot.
4. Cover a rejected host implementation in `testdata/hostbinders/main.go`. In `resource_contract_test.go`, `TestAHostsOwnTypeIsNoBuilder` checks for the wrong signature of `BindTable` and the missing `BindAction`. Match each intended diagnostic so an unrelated compiler error can't pass the test.

Find similar constraints where the builder is accepted.

| Receiver                                | Look for                                                                                                                            |
| --------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| Resource, transfer or dashboard         | `FormSchema`, `TableSchema`, `ImportSchema`, `ExportSchema` and `WidgetItem`. The `widgetBinder` alias refers to `bind.WidgetItem`. |
| Program access and server configuration | `AIAccess`, `APIAccess`, `APIServer`, `MCPServer` and `AssistantSettings`                                                           |
| Action placements and content           | `action.Item`, `form.Action`, `form.RecordHeaderAction` and `action.InfolistSchema`                                                 |
| Actions on the signed-in user           | `halogen.PanelAction`, `accounts.PanelAction` and `navigation.PanelAction` share `bind.PanelActionBinder`.                          |
| Navigation destinations                 | `navigation.Resource`, `navigation.Page`, `navigation.Cluster` and `navigation.Parent`                                              |

Navigation bindings can point straight at data. Use `bind.NavigationItemOf`, `bind.MenuItemOf` and `bind.NavigationItemsOf` for the item, menu item and grouped items. This avoids allocating a method value per binding whenever `NavigationFunc` runs. The target bindings in `resource_contract.go` carry the resource or page that belongs to the panel.

Use a concrete type if the host has a single choice. `accounts.NewRegistration` takes a callback returning `*form.Form`. `assistant.Assistant.Widgets` takes `...*widgets.Item`. Keep the accounts' shared bindings in `internal/accountsession`. Check an optional pointer before calling a promoted method. `Panel.Registration` accepts nil, while a typed nil from a resource's `AI` or `API` callback needs a boot error.

Pass the information the next package needs through the binding. `form.FormData` embeds an alias of `bind.FormData`. The form supplies `runState` to `BindFormAction` via `bind.FormActionBinder[*form.State]`. Entries call `Binds` through their embedded `form.Entry`. An infolist calls `form.New(i.components...).BindInfolistLayout` for the layout. The callback passed to `action.Definition.Content` can return any builder that satisfies `action.InfolistSchema`.
