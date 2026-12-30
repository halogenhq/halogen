# Tags Input

Let your team type a list of short words, such as labels or keywords.

## Introduction

A tags input lets your team type several short values into one field. Each value becomes a tag:

```go title="admin/customers.go" preview="A Tags input holding the tags wholesale and vip."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers tags a customer.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTagsInput(&c.Tags),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name),
			)
		})
}

```

The tags are saved as a JSON list. The field's type is `db.JSON[[]string]`, or a pointer to it.

Your team presses Enter to add a tag. If they leave the input with some text still in it, that text becomes a tag as well. The input skips a tag that is already in the list.

If each tag is a record that your team chooses by its title, use a [relationship select](relationship-select.md). The [Tags plugin](https://halogenhq.dev/plugins/tags) uses this input for the tags of Spatie's laravel-tags.

Like every field, a tags input has methods for its [label, help and required mark](fields.md).

## Saving the tags as text

If you keep the tags in a text column, you may join them with a separator. Pass it to `form.NewSeparatedTagsInput`:

```go title="admin/products.go" preview="A Keywords input holding over-ear, noise cancelling, bluetooth and travel."

// KeywordsForm joins the search words with commas.
func KeywordsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewSeparatedTagsInput(&p.Keywords, ",").
			HelperText("Words shoppers search for, such as \"earbuds\"."),
	)
}

```

The column then holds text such as `over-ear,bluetooth`. If there are no tags, Halogen saves `null` when the column is nullable.

Typing the separator also adds a tag, so a tag can't contain it. If yours might, save a JSON list instead. The separator can't be empty or only spaces, or the panel doesn't start.

## Suggesting tags

You may offer the tags that your team uses most with the `Suggestions` method:

```go title="admin/customers.go" preview="An open Tags input suggesting wholesale, vip and press."

// SuggestedTagsForm offers the tags the team uses most.
func SuggestedTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).Suggestions("wholesale", "vip", "press"),
	)
}

```

Your team may still type any other tag. If someone types a suggested tag with other capitals, such as `VIP`, the input adds it as you wrote it.

## Taking only suggested tags

If your team shouldn't add other tags, call the `WithoutNewTags` method:

```go title="admin/customers.go"

// KnownTagsForm takes no tag but the three that it suggests.
func KnownTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).Suggestions("wholesale", "vip", "press").WithoutNewTags(),
	)
}

```

While someone types a tag that you don't suggest, the list says that nothing matches, and Enter adds nothing. The server checks each tag again when the form is saved. A record keeps the tags that it already has, even if you don't suggest them.

The input needs `Suggestions` or [a search of your own](#store-related-values), or the panel doesn't start.

### Letting some users add a tag

Sometimes only a few people should add a tag. You may name the ability that decides using `NewTagsFor`:

```go title="admin/customers.go"

// AdminTagsForm takes other tags from an admin alone.
func AdminTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).Suggestions("wholesale", "vip", "press").NewTagsFor(policies.CreateTag),
	)
}

```

Pass a function of a policy that takes no record. In this example, an admin may add any tag, and everyone else chooses from the three.

### Changing the message

You may replace the message that shows when nothing matches using `EmptyMessage`:

```go title="admin/customers.go"

// ExplainedTagsForm says whom to ask for another tag.
func ExplainedTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).
			Suggestions("wholesale", "vip", "press").
			WithoutNewTags().
			EmptyMessage("No such tag. Ask an admin to add it."),
	)
}

```

Someone who may add a tag never sees this message.

## Setting the default tags

You may start the create page with some tags using the `Default` method:

```go title="admin/customers.go" preview="A Tags input that starts with wholesale."

// WholesaleTagsForm starts each customer as a wholesale one.
func WholesaleTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).Default("wholesale"),
	)
}

```

If the tags depend on who is creating the record, pass a function to [`DefaultFunc`](fields.md#setting-a-default).

## Adding a tag with other keys

Some people separate tags with a comma or a space. You may let those keys add a tag using `SplitKeys`:

```go title="admin/customers.go"

// SplitTagsForm adds a tag on a comma or a space.
func SplitTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).SplitKeys(schema.SplitKeyComma, schema.SplitKeySpace),
	)
}

```

You may choose from a comma, a semicolon, a space and Tab. Enter always works. If you include a space, nobody can type a tag of two words.

## Changing how the tags look

You may show some text before each tag using `TagPrefix`:

```go title="admin/customers.go" preview="The tags wholesale and vip, each with a hash before it."

// HashTagsForm shows a hash before each tag.
func HashTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).TagPrefix("#"),
	)
}

```

To show text after each tag, use `TagSuffix`:

```go title="admin/customers.go" preview="The tags wholesale and vip, each followed by the word customer."

// CustomerTagsForm shows a word after each tag.
func CustomerTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).TagSuffix(" customer"),
	)
}

```

This text is only for display. The saved tag is still `wholesale`.

By default, the tags are gray. You may choose another color using the `Color` method:

```go title="admin/customers.go" preview="The tags wholesale and vip in light blue."

// ColoredTagsForm draws the tags in the info color.
func ColoredTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).Color(schema.ColorInfo),
	)
}

```

## Checking the tags

### Limiting the number of tags

You may set the lowest and highest number of tags using `MinItems` and `MaxItems`:

```go title="admin/customers.go"

// LimitedTagsForm keeps up to five tags.
func LimitedTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).MinItems(1).MaxItems(5),
	)
}

```

Once the field holds the highest number, the input adds no more. If someone removes every tag, `MinItems(1)` refuses the empty list. To mark the field as required too, use `Required`.

### Checking each tag

You may check every tag with the same validation rules using the `TagRules` method. These tags may only have letters, numbers, dashes and underscores, up to 20 characters:

```go title="admin/customers.go"

// OneWordTagsForm takes short tags of one word.
func OneWordTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).TagRules(rule.AlphaDash, rule.Max(20)),
	)
}

```

### Accepting very long lists

By default, the server refuses more than 500 tags in one field. You may change this number using `MaxItemsForProcessing`:

```go title="admin/customers.go"

// ManyTagsForm reads up to a thousand tags.
func ManyTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).MaxItemsForProcessing(1_000),
	)
}

```

## Cleaning the tags

If people type characters that you don't want to save, you may remove them using `StripCharacters`. Here `#vip` is saved as `vip`:

```go title="admin/customers.go"

// PlainTagsForm removes every hash from the tags.
func PlainTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).StripCharacters("#"),
	)
}

```

The input always trims the spaces around a tag that someone types. By default, the server trims each tag too, unless your [panel's defaults](fields.md#setting-panel-defaults) turn this off. You may decide it for one field using `Trim` or `WithoutTrim`, as on a [text input](text-input.md#cleaning-text-before-validation).

## Reordering tags

Tags are saved in the order they appear. You may let your team change that order using the `Reorderable` method, which adds a handle and two arrow buttons to each tag:

```go title="admin/customers.go" preview="The tags wholesale and vip, each with a handle and two arrow buttons."

// OrderedTagsForm lets the team drag the tags.
func OrderedTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).Reorderable(),
	)
}

```

The handles also work from the keyboard. Press Space to pick up a tag, move it with the arrow keys and press Space again.

You may leave out the arrow buttons using `WithoutReorderingButtons`. Some people can't drag, so only do this if the order hardly matters:

```go title="admin/customers.go" preview="The tags wholesale and vip, each with a handle to drag it by."

// DraggedTagsForm moves a tag by its handle alone.
func DraggedTagsForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTagsInput(&c.Tags).Reorderable().WithoutReorderingButtons(),
	)
}

```

## Loading and saving the tags yourself

Sometimes no column holds the tags. For example, they may be rows of a table that several models share. You may then write a [related value](../customization/custom-components.md#storing-a-value-in-another-table), which loads the tags of each record, searches them and saves them.

Your type must implement `form.RelatedValue`, with its `Load` and `Save` methods. To suggest tags, implement `form.RelatedSearcher` too, with `Search` and `Labels`. Then pass it to `form.NewRelatedTagsInput` with a pointer to a field tagged `db:"-"`:

```go title="admin/products.go"

// TagNames keeps a product's tags by name in its product_tag rows.
type TagNames struct{}

// Load returns the names of the tags of each of products.
func (TagNames) Load(ctx context.Context, products []*models.Product) ([][]string, error) {
	names := make([][]string, len(products))
	for i, product := range products {
		tags, err := db.Table("product_tag").WhereEq("product_id", product.ID).Pluck[int64](ctx, "tag_id")
		if err != nil {
			return nil, err
		}
		if names[i], err = db.Table("tags").WhereIn("id", tags).Pluck[string](ctx, "name"); err != nil {
			return nil, err
		}
	}

	return names, nil
}

// Search returns the first 20 tags whose name contains search.
func (TagNames) Search(ctx context.Context, search string) ([]schema.SelectOption, error) {
	names, err := db.Table("tags").WhereContains("name", search).OrderBy("name").Limit(20).Pluck[string](ctx, "name")

	return nameOptions(names), err
}

// Labels returns the options of the tags among names that exist.
func (TagNames) Labels(ctx context.Context, names []string) ([]schema.SelectOption, error) {
	names, err := db.Table("tags").WhereIn("name", names).Pluck[string](ctx, "name")

	return nameOptions(names), err
}

func nameOptions(names []string) []schema.SelectOption {
	options := make([]schema.SelectOption, len(names))
	for i, name := range names {
		options[i] = schema.SelectOption{Value: name, Label: name}
	}

	return options
}

// Save links product to the tags of names, and creates those that don't exist.
func (TagNames) Save(ctx context.Context, product *models.Product, names []string, _ *form.Save) (*form.Change, error) {
	tags := make([]int64, len(names))
	for i, name := range names {
		tag, err := model.Query[models.Tag]().WhereEq("name", name).OrWhere("slug", "=", str.Slug(name)).First(ctx)
		if db.IsNotFound(err) {
			tag = models.Tag{Name: name, Slug: str.Slug(name)}
			err = model.Create(ctx, &tag)
		}
		if err != nil {
			return nil, err
		}
		tags[i] = tag.ID
	}
	_, err := model.Sync(ctx, product, "tags", tags)

	return nil, err
}

// TagNamesForm suggests the tags that the store has.
func TagNamesForm(p *models.Product) *form.Form {
	return form.New(
		form.NewRelatedTagsInput[models.Product](&p.TagNames, TagNames{}),
	)
}

```

The value of each option is the tag. The input doesn't show the option's label.

`Save` receives every tag in the input, in order. Here it creates the tags that don't exist. Halogen saves them in the same transaction as the record, so a failure undoes both.

If you also call `WithoutNewTags` or `NewTagsFor`, the server passes each tag that the record doesn't have to `Labels`. It refuses the ones that aren't in the answer.

### Changing the search delay

Halogen waits for the user to stop typing before it searches on the server. If your search is slow, you may wait longer using the `SearchDebounce` method:

```go title="admin/products.go"

// PatientTagsForm waits half a second before it searches.
func PatientTagsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewRelatedTagsInput[models.Product](&p.TagNames, TagNames{}).SearchDebounce(500 * time.Millisecond),
	)
}

```

## Available methods

A tags input also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Tags | `NewTagsInput` | Edit a list of short values. |
| Text column | `NewSeparatedTagsInput` | Join the tags with a separator. |
| Custom storage | `NewRelatedTagsInput` | Load, search and save the tags in your own code. |
| Suggestions | `Suggestions` | Offer tags without limiting the choices. |
| Other tags | `WithoutNewTags`, `NewTagsFor` | Take only suggested tags, from everyone or from those without an ability. |
| Empty message | `EmptyMessage` | Change the text that shows when nothing matches. |
| Search delay | `SearchDebounce` | Wait longer before a search. |
| Keys | `SplitKeys` | Add a tag with other keys besides Enter. |
| Text | `TagPrefix`, `TagSuffix` | Show text before or after each tag. |
| Color | `Color` | Color the tags. |
| Count | `MinItems`, `MaxItems` | Limit the number of tags. |
| Rules | `TagRules` | Check each tag. |
| Request limit | `MaxItemsForProcessing` | Change the limit of 500. |
| Cleaning | `StripCharacters`, `Trim`, `WithoutTrim` | Remove characters or surrounding spaces. |
| Order | `Reorderable`, `WithoutReorderingButtons` | Move the tags, or by their handles alone. |
| Initial value | `Default`, `DefaultFunc` | Prefill the create page. |
