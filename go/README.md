# halogen-settings for Laravel for Go

Typed groups of settings for a [Halogen](https://github.com/halogenhq/halogen) panel's settings page and your application's own code, in one table behind the application's cache, with their secrets encrypted.

## Installation

The module has no release yet, so add it from its repository:

```shell
go get github.com/halogenhq/halogen-settings/go@main
```

List the plugin on the panel. It brings the `halogen_settings` table's migration, which `migrate` runs with yours:

```go
halogen.NewPanel("admin", policies.ViewPanel).Plugins(settings.New[models.User]())
```

## A group

A group is a struct of yours, with a `Group` method that names it and an optional `Defaults`:

```go
type PaymentSettings struct {
	Provider string      `json:"provider"`
	APIKey   form.Secret `json:"api_key"`
}

func (PaymentSettings) Group() string { return "payments" }

func (PaymentSettings) Defaults() PaymentSettings { return PaymentSettings{Provider: "stripe"} }
```

The group is one row, whose values are the struct's JSON. A field that the row doesn't hold keeps its default, so a field that you add needs no migration. A value that the struct no longer declares stays in the row.

A `form.Secret` is stored encrypted with the application's key, in the table and in the cache, and decrypted with a key of `APP_PREVIOUS_KEYS` too. Your code reads it with `Expose`.

## The page

A schema page edits the group through its `Store`, and keeps its own policy, form and actions:

```go
halogen.NewPage[PaymentSettings]("Payments", policies.ViewSettings).
	Form(func(s *PaymentSettings) *form.Form {
		return form.New(form.NewTextInput(&s.Provider), form.NewTextInput(&s.APIKey))
	}).
	SubmitFor(policies.UpdateSettings).
	Store(settings.Store[PaymentSettings, models.User]())
```

The page never sends the key to the browser, and a blank input keeps it. Each save is checked against the group's revision, read with its row locked, so a save that another overtook writes nothing, and the form merges the other save's values with the user's. The activity log records each save, with the key masked.

Under a panel with tenants, `settings.TenantStore[PaymentSettings, models.User, int64]()` gives each tenant a group of its own, which starts from the struct's defaults.

## In your code

```go
payments, err := settings.Load[PaymentSettings](ctx)
if err != nil {
	return err
}
client := gateway.New(payments.Provider, payments.APIKey.Expose())
```

`LoadTenant` reads a tenant's group, and `Save` and `SaveTenant` write one. A request reads a group from the cache once, and the database only when the cache lacks it. A save puts the group in the cache once its transaction commits.

## Tests

The tests run on SQLite, or on the database that `DATABASE_URL` names:

```shell
go test ./...
```

## License

Licensed under the [MIT license](../LICENSE).
