# halogen-tags for Laravel for Go

Spatie's tags, through `github.com/spatie/laravel-tags-go`, in a [Halogen](https://github.com/halogenhq/halogen) panel.

## Installation

The module has no release yet, so add it from its repository:

```shell
go get github.com/halogenhq/halogen-tags/go@main
```

List the plugin on the panel. It registers Spatie's package, whose `tags` and `taggables` migrations `migrate` runs with yours:

```go
halogen.NewPanel("admin", policies.ViewPanel).Plugins(
	tags.New[models.User]().Page(tags.NewPage("topic").PluralModelLabel("Topics")).Owner[models.Meetup](),
)
```

The panel's user implements `tags.User`, whose `CanManageTags` decides who opens the Tags pages:

```go
func (u User) CanManageTags() bool { return u.Role == RoleEditor }
```

## A type of tags

A model keeps its tags in a field tagged `db:"-"`, and `Tags` names one type of them:

```go
type Meetup struct {
	ID     int64         `json:"id"`
	Title  string        `json:"title"`
	Topics []tags.Choice `json:"topics" db:"-"`
}

topics := tags.OfType[models.Meetup]("topic").CreatesTagsFor(policies.CreateTopics)
form.New(topics.Input(&m.Topics).Label("Topics"))
table.New(topics.Column("topic_names")).Filters(topics.Filter[models.User]("topics"))
entries.New(topics.Entry("topic_names"))
```

- The field's value is `[{ "id": 3, "name": "Rust" }]`, and a new tag is `{ "name": "ai" }`, which a save creates for a user whom `CreatesTagsFor` allows.
- The field searches its type's tags in the reader's locale through its options, and writes its type alone through Spatie's `SyncWithType`.
- A `ReplicateAction` gives the copy the source's tags, and an import column takes a cell of names separated by commas, each the type's tag of that name or a new one.

## The filter

`Filter[models.User](name)` keeps the records with any of the chosen tags, and `FilterMatchingAll[models.User](name)` those with every one of them, over the assignments that Spatie's `SQLPivots` selects. A filter offers the type's tags as the user types, and a tag of another type in the URL filters by nothing.

## The Tags pages

`Page(tags.NewPage("topic"))` adds the page of a type's tags at `{panel}/topic-tags`, or at the `Slug` you give it. It lists the tags with how many records carry them, in the order that Spatie keeps, which a drag changes. **Rename** names a tag in each language, and refuses a name that another tag of the type has in that language. **Delete** removes a tag, and Spatie's foreign key takes it off every record.

## Tenants

Spatie's tags have no tenant column, so under a tenant each type is the tenant's own, stored as `topic:Publication:3` from `tenancy.ID`, and the untyped tags under the tenant alone. `SharedType("language")` keeps one set of a type's tags for every tenant, and `SharedUntyped()` the untyped ones.

Halogen's Go resources narrow their records with no request, so under a tenant a Tags page lists the tags of a shared type alone.

## A deleted owner

`Owner[models.Meetup]()` listens to `model.Deleted[models.Meetup]` in the delete's transaction and takes the meetup's tags off it, as Spatie's `DetachAll` does. Name each model whose tags a field writes. A delete of a query bypasses it, as it does every model event.

## Tables

The plugin reads the assignments' table and its owner columns from `TAGS_TABLE` and `TAGS_MORPH_NAME`, as Spatie's port does, so a table that you configure in code rather than in `.env` isn't followed.
