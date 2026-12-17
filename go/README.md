# halogen-tags for Laravel for Go

Spatie's tags, through `github.com/spatie/laravel-tags-go`, in a [Halogen](https://github.com/halogenhq/halogen) panel.

## Installation

The module has no release yet, so add it from its repository:

```shell
go get github.com/halogenhq/halogen-tags/go@main
```

List the plugin on the panel. It registers Spatie's package, whose `tags` and `taggables` migrations `migrate` runs with yours:

```go
halogen.NewPanel("admin", policies.ViewPanel).Plugins(tags.New[models.User]())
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
table.New(topics.Column("topic_names"))
entries.New(topics.Entry("topic_names"))
```

- The field's value is `[{ "id": 3, "name": "Rust" }]`, and a new tag is `{ "name": "ai" }`, which a save creates for a user whom `CreatesTagsFor` allows.
- The field searches its type's tags in the reader's locale through its options, and writes its type alone through Spatie's `SyncWithType`.
- The assignments are read from Spatie's default `taggables` table.
