# Managing Relationships

List, create, attach and associate related records on the pages of the record that owns them.

## Introduction

A relation manager is a table of related records on the Edit and View pages of their owner. Your team opens a customer and finds that customer's orders below the form. They can add, edit and delete orders there without leaving the page.

If you need something smaller or larger, use another tool:

- To choose one related record in a form, use a [relationship select](../forms/relationship-select.md).
- To edit a few short rows with their owner, use a [repeater](../forms/repeater.md).
- To give each related record its own pages, use a [nested resource](nested-resources.md).

## Creating a relation manager

The `make:halogen-relation-manager` command writes a manager for a relationship. Give it the owner's model and the relationship's name:

```sh
laravel make:halogen-relation-manager Customer Orders
```

The command reads the related model and its table, and fills in the form and the columns. Run your migrations first.

A manager has its own `Form` and `Table`, which work like those of a resource. The owner's resource lists it using `RelationManagers`, which the command does for you:

```go title="admin/customers.go" preview="The orders of a customer with their number, status, total and date, under a New order button."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// OrdersManager lists a customer's orders under the customer.
func OrdersManager() *halogen.RelationManager[models.Customer, models.Order, models.User] {
	return panels.NewRelationManager(func(c *models.Customer) *[]models.Order { return &c.Orders }).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Icon(schema.IconShoppingCart).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Prefix("#").Required().MaxLength(20).Unique(),
				form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number).Prefix("#").Searchable(),
				table.NewTextColumn(&o.Status).
					Badge().
					EnumLabels(models.OrderStatuses...).
					EnumColors(models.OrderStatuses...),
				table.NewTextColumn(&o.Total).Money("USD"),
				table.NewTextColumn(&o.PlacedAt).DateTime().Sortable(),
			)
		})
}

// Customers shows each customer's orders on the customer's pages.
func Customers() *Resource[models.Customer] {
	return panels.NewResource[models.Customer]().
		Policy(Policy[models.Customer]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required().MaxLength(255))
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		}).
		RelationManagers(OrdersManager())
}

```

The function you pass to `NewRelationManager` returns the owner's slice of related records. If the owner has one related record, such as a customer's address, use `NewHasOneRelationManager` and return the pointer field. The command doesn't write this kind.

By default, the header has a create button, and each row has **Edit** and **Delete**. The forms open over the page. Clicking a row opens the same form as its **Edit** button, or as its **View** button if there's no **Edit**. Without either, it does nothing. An order created here belongs to the customer, so the form needs no customer field.

**View** shows the related record as its own View page does, so an order opens with the [infolist](../infolists/index.md) of the orders' resource. If that resource has no infolist, **View** shows the manager's form with every field read-only. A form that also writes [a join row](#show-the-join-rows-columns) always shows, since the infolist can't hold those fields.

You must also register a resource for the related model in the panel. The manager uses that resource's scope and policy, so your team sees the same orders here as on the Orders list. It doesn't run that resource's lifecycle hooks. It has [its own](#running-code-around-a-write).

### Changing the names and inputs

The names in buttons and messages come from the related resource. If the form has fields that the model doesn't, use `FormWithExtra` instead of `Form`. You may read those values in the manager's hooks.

A relationship select in the form may [create and edit its options](../forms/relationship-select.md#creating-a-record-from-the-select), and [choose from a table](../forms/relationship-select.md#choosing-a-record-from-a-table).

### Taking files

The form may take [files](../forms/file-upload.md). The manager keeps and deletes them the way the resource's own form does:

```go title="admin/suppliers.go" preview="The form of a product under its supplier, with the name Aria Wireless Headphones and a manual, aria-manual.pdf."
Form(func(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required().MaxLength(255),
		form.NewFileUpload(&p.Manual).
			Disk("public").
			Directory("manuals").
			AcceptedFileTypes("application/pdf"),
	)
})
```

Put the file field in the related resource's form too, so its files are deleted when someone deletes the record on that resource's own page.

The modals of the manager's own actions take no file. If you need one there, use a nested resource and [show its list on the parent's page](nested-resources.md#list-the-records-in-a-relation-manager).

## Deciding who can use a manager

The manager only appears if the user may list the related records. The page then decides what they can do:

- On Edit, they may use every button that the policy of the related model allows.
- On View, they may look at a record, export, and run your own actions. The built-in buttons that write, such as create, edit, delete and attach, are left out.

The user also needs access to the owner: `Update` on the customer for Edit, and `View` for View.

Your own actions show on View because each one checks its own permission. For example, a support agent who may not edit a customer can still open them and mark one of their orders as shipped, if the policy of the order allows it. To keep an action off View, refuse it in its policy.

### Writing from the View page

If your team should also create, edit and delete from View, use `WithoutReadOnly`:

```go title="admin/customers.go"
customers.RelationManagers(OrdersManager().WithoutReadOnly())
```

The policy of the related model still decides each write. A user who may only view the customer can then change the orders that the policy allows.

## Changing the title and icon

By default, the title comes from the relationship's name. You may change it using `Title`, and add an icon using `Icon`:

```go title="admin/customer_orders.go"
Title("Purchases").
Icon(schema.IconShoppingBag).
```

## Showing several managers

A single manager appears as a section below the form. Several managers appear as tabs, in the order you add them:

```go title="admin/customers.go"
customers.RelationManagers(OrdersManager(), ItemsManager())
```

To link to a tab, add its relationship to the address, such as `?relation=orders`.

### Loading a table with the page

A manager loads its table when the user first scrolls to it or opens its tab. To send the orders with the page, use `Eager`. The page then waits for that query.

You may also leave a manager out of one page using `HiddenOn`. Here, the items only appear on View:

```go title="admin/customers.go"
customers.RelationManagers(
	OrdersManager().Eager(),
	ItemsManager().HiddenOn(schema.OperationEdit),
)
```

Managers never appear on Create, because the owner doesn't exist yet.

### Grouping managers in one tab

You may put several managers under one tab using `NewRelationGroup`. It may have an `Icon` too:

```go title="admin/customers.go"
customers.RelationManagers(
	halogen.NewRelationGroup("Sales", OrdersManager(), ItemsManager().Eager()).
		Icon(schema.IconShoppingCart),
)
```

### Placing the form in a tab

If the form is long, your team has to scroll past it to reach the orders. You may make the form the first tab instead using `CombineRelationManagersWithFormTabs`:

```go title="admin/customers.go"
customers.
	RelationManagers(OrdersManager()).
	CombineRelationManagersWithFormTabs()
```

### Counting records on the tab

You may show a count beside the title using `BadgeFunc`. This example shows no badge for a customer without orders:

```go title="admin/customer_orders.go"
BadgeFunc(func(ctx context.Context, c *models.Customer) (*schema.NavigationBadge, error) {
	orders, err := model.Query[models.Order]().WhereEq("customer_id", c.ID).Count(ctx)
	if err != nil || orders == 0 {
		return nil, err
	}

	return &schema.NavigationBadge{Label: strconv.Itoa(orders)}, nil
}).
```

Halogen doesn't apply the related resource's scope to this query. If the scope hides some orders from the user, add the same condition to the count. If the query fails, the tab shows no badge and Laravel reports the error.

### Hiding a manager for some owners

To show a manager for only some owners, return a boolean from `VisibleFunc`. It receives the owner:

```go title="admin/customer_orders.go"
VisibleFunc(func(c *models.Customer) bool { return c.DeletedAt == nil }).
```

A hidden manager also refuses requests sent to it directly.

## Attaching existing records

In a many-to-many relationship, both records already exist and a join table links them. For example, a supplier sells many products, and a product may come from several suppliers:

```go title="models/supplier.go"

// Supplier is a company that the shop buys products from, which the
// product_supplier join table links to them.
type Supplier struct {
	model.Model

	ID        int64     `json:"id"`
	Name      string    `json:"name"`
	Email     string    `json:"email"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`

	Products []Product `json:"products,omitzero" model:"belongs_to_many"`
}

// Supply is the row of product_supplier that links a supplier to a product
// it delivers.
type Supply struct {
	// Preferred is whether the shop orders the product from this supplier
	// first.
	Preferred bool `json:"preferred"`
	// LeadTimeDays is how many days the supplier's deliveries take.
	LeadTimeDays *int32 `json:"lead_time_days"`
}

```

`NewAttachAction` adds a button above the table, so your team can choose a product to link. `NewDetachAction` removes one link, and `NewDetachBulkAction` removes the selected ones:

```go title="admin/suppliers.go" preview="The Attach dialog over the products of a supplier, with a select to choose a product."

// ProductsManager links a supplier to the products it sells.
func ProductsManager() *halogen.RelationManager[models.Supplier, models.Product, models.User] {
	return panels.NewRelationManager(func(s *models.Supplier) *[]models.Product { return &s.Products }).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Searchable(),
				table.NewTextColumn(&p.Stock).Numeric(0),
			)
		}).
		HeaderActions(action.NewAttachAction()).
		RecordActions(action.NewDetachAction()).
		ToolbarActions(action.NewDetachBulkAction())
}

```

The select shows each product by its `RecordTitleAttribute`, so you need one to attach records.

Detaching asks for confirmation. It removes the link and keeps the product. To attach or detach a product, the user needs permission to update it.

The same actions work with a polymorphic join table, where each link also holds the owner's type.

### Searching other columns

By default, the select searches the record's title and loads its options as the user types. You may choose other columns using `SearchColumns`, and load the first options when the dialog opens using `Preload`:

```go title="admin/suppliers.go"
attach := action.NewAttachAction().Preload().
	SearchColumns(func(p *shop.Product) []any { return []any{&p.SKU, &p.Name} })
```

### Limiting the choices

You may narrow the options using `Scope`. The server checks this too, so nobody can attach a record that the query doesn't find:

```go title="admin/suppliers.go"
attach := action.NewAttachAction().
	Scope(func(products *model.Builder[shop.Product]) *model.Builder[shop.Product] {
		return products.WhereEq("status", shop.ProductStatusActive)
	})
```

### Choosing from a table

If a name isn't enough to choose the right product, you may show the related resource's table in the dialog using `PickFromTable`. Your team can then search, sort and filter it. A table needs more room, so make the dialog wider using `ModalWidth`:

```go title="admin/suppliers.go"
attach := action.NewAttachAction().PickFromTable().ModalWidth(schema.Width4XL)
```

### Attaching a record twice

The select leaves out records that are already attached, so your team links a record once.

Sometimes two links to one record mean something of their own, such as two deliveries of one product. Give the join table an `id`, a model and a resource, and [create a relation manager](#creating-a-relation-manager) over the owner's one-to-many relationship to that model. Each link is then a record that your team creates, edits and deletes by itself.

### Storing details about the link

A join table may hold more than two keys. In this store, each link also has the supplier's lead time and whether the store orders from it first.

You may ask for those values when your team attaches a product, using `JoinRowForm`. Show them in the table using `NewJoinRowTextColumn` and `NewJoinRowIconColumn`. The edit action lets your team change them later:

```go title="admin/suppliers.go" preview="The Attach dialog with a product select, a Preferred toggle and a lead time in days."
Table(func(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name).Searchable(),
		table.NewJoinRowIconColumn(func(s *models.Supply) *bool { return &s.Preferred }).Boolean(),
		table.NewJoinRowTextColumn(func(s *models.Supply) **int32 { return &s.LeadTimeDays }).Suffix(" days"),
	)
}).
JoinRowForm(func(s *models.Supply) *form.Form {
	return form.New(
		form.NewToggle(&s.Preferred),
		form.NewTextInput(&s.LeadTimeDays).MinValue(0).Suffix("days"),
	)
}).
HeaderActions(action.NewAttachAction()).
Form(func(p *models.Product) *form.Form {
	return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
}).
RecordActions(action.NewEditAction(), action.NewDetachAction())
```

The same fields appear in the edit form, below those of the product. Both parts are saved together, and the [check for stale saves](editing-records.md#stale-saves) covers both.

There are a few limits:

- The header needs the attach action, since that's where the values are first asked for.
- The product's own form can't have a field named `join_row`.
- Your team can't sort or search the table by a column of the link.
- The link's form can't have file uploads, relationship selects, unique rules or fields that call the server while your team types.

If each pair may exist only once, add a unique index to the join table.

## Associating existing records

In a one-to-many relationship, the related record holds the owner's key. `NewAssociateAction` lets your team give an existing record to this owner. In this example, an order moves to the teammate who took it by phone:

```go title="admin/phone_orders.go"
import (
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// Teammate is a member of the team, with the orders they took by phone.
type Teammate struct {
	model.Model

	ID   int64  `json:"id"`
	Name string `json:"name"`

	PhoneOrders []models.Order `json:"phone_orders,omitzero" model:"has_many,foreign_key=user_id"`
}

// TableName returns the table that holds the team.
func (Teammate) TableName() string { return "users" }

// PhoneOrdersManager hands an order to the teammate who took it.
func PhoneOrdersManager() *halogen.RelationManager[Teammate, models.Order, models.User] {
	return panels.NewRelationManager(func(t *Teammate) *[]models.Order { return &t.PhoneOrders }).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number).Searchable(),
				table.NewTextColumn(&o.Total).Money("USD"),
			)
		}).
		HeaderActions(action.NewAssociateAction()).
		RecordActions(action.NewDissociateAction()).
		ToolbarActions(action.NewDissociateBulkAction())
}

```

`NewDissociateAction` and `NewDissociateBulkAction` clear the key and keep the order, so the column must accept null. To keep some records with their owner, [show the action on the others only](../actions/built-in-actions.md#showing-it-on-some-records).

The dialog has the same options as the attach dialog.

Your team needs permission to update each record they associate or dissociate. If the form of the related resource has a field for the owner's key, they must be allowed to change that field too.

### Associating through a polymorphic relationship

A polymorphic relationship stores the owner's type beside its key. For example, a note may belong to a supplier or to another kind of record:

```go title="models/note.go"

// Notable is what the team keeps notes on.
type Notable interface{ notable() }

// Note is a note of the team's, on a supplier, or on nothing until someone
// files it.
type Note struct {
	model.Model

	ID          int64     `json:"id"`
	Body        string    `json:"body"`
	NotableType *string   `json:"notable_type"`
	NotableID   *int64    `json:"notable_id"`
	CreatedAt   time.Time `json:"created_at"`
	UpdatedAt   time.Time `json:"updated_at"`

	Notable Notable `json:"notable,omitzero" model:"morph_to"`
}

// Supplier is a company that the shop buys products from.
type Supplier struct {
	model.Model

	ID        int64     `json:"id"`
	Name      string    `json:"name"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`

	Notes []Note `json:"notes,omitzero" model:"morph_many,name=notable"`
}

func (*Supplier) notable() {}

```

The same actions write both columns, and dissociating clears both. Halogen reads the two columns from the model:

```go title="admin/supplier_notes.go"

// NotesManager keeps the team's notes on a supplier.
func NotesManager() *halogen.RelationManager[models.Supplier, models.Note, models.User] {
	return panels.NewRelationManager(func(s *models.Supplier) *[]models.Note { return &s.Notes }).
		RecordTitleAttribute(func(n *models.Note) *string { return &n.Body }).
		Form(func(n *models.Note) *form.Form {
			return form.New(form.NewTextarea(&n.Body).Required().MaxLength(2000))
		}).
		Table(func(n *models.Note) *table.Table {
			return table.New(
				table.NewTextColumn(&n.Body).Limit(80).Searchable(),
				table.NewTextColumn(&n.CreatedAt).DateTime().Sortable(),
			)
		}).
		HeaderActions(action.NewCreateAction(), action.NewAssociateAction()).
		RecordActions(action.NewEditAction(), action.NewDissociateAction())
}

```

## Listing records through another relationship

A customer has no direct link to the items they bought, because the items belong to orders. A `has_many_through` relationship reaches them, and a manager can list them:

```go title="admin/customer_items.go" preview="Everything a customer bought, with the product, the order, the quantity and the price."

// ItemsManager lists what a customer bought, through their orders.
func ItemsManager() *halogen.RelationManager[models.Customer, models.OrderItem, models.User] {
	return panels.NewRelationManager(func(c *models.Customer) *[]models.OrderItem { return &c.Items }).
		Form(func(i *models.OrderItem) *form.Form {
			return form.New(form.NewTextInput(&i.Quantity).Required().MinValue(1))
		}).
		Table(func(i *models.OrderItem) *table.Table {
			return table.New(
				table.NewTextColumn(&i.Product.Name).Label("Product").Searchable(),
				table.NewTextColumn(&i.Order.Number).Label("Order").Prefix("#"),
				table.NewTextColumn(&i.Quantity).Numeric(0),
				table.NewTextColumn(&i.UnitPrice).Money("USD"),
			)
		}).
		RecordActions(action.NewViewAction())
}

```

This manager has no create button by default, because Halogen can't tell which order should receive the item.

To offer one, ask for the order in the form. Then add `NewCreateAction` and write the item yourself in `CreateRecordFunc`:

```go title="admin/customer_items.go"
Form(func(i *models.OrderItem) *form.Form {
	return form.New(
		form.NewSelect(&i.OrderID).Relationship(&i.Order, &i.Order.Number).Required(),
		form.NewSelect(&i.ProductID).Relationship(&i.Product, &i.Product.Name).Required(),
		form.NewTextInput(&i.Quantity).Required().MinValue(1),
		form.NewTextInput(&i.UnitPrice).Required(),
	)
}).
HeaderActions(action.NewCreateAction()).
CreateRecordFunc(func(ctx context.Context, i *models.OrderItem) (*models.OrderItem, error) {
	return i, model.Create(ctx, i)
})
```

You may also replace the write of one button using `CreateFunc` on the create action.

## Choosing the buttons

You may choose a manager's buttons in three places:

- `HeaderActions` sets the buttons above the table.
- `RecordActions` sets the buttons on each row.
- `ToolbarActions` sets the buttons for selected rows. There are none by default.

Your list replaces the default buttons, so name each one you want to keep. This manager adds **Mark as shipped** before **Edit** and **Delete**:

```go title="admin/customer_orders.go"

// OrdersManager ships a customer's open orders from their rows.
func OrdersManager() *halogen.RelationManager[models.Customer, models.Order, models.User] {
	return panels.NewRelationManager(func(c *models.Customer) *[]models.Order { return &c.Orders }).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Prefix("#").Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Prefix("#").Searchable())
		}).
		RecordActions(
			action.NewRecordAction(MarkAsShipped{}),
			action.NewEditAction(),
			action.NewDeleteAction(),
		)
}

```

An action's own permission applies to each related record. An action that [makes a file](../actions/results-and-undo.md#kept-files) works here too.

### Linking a row to its page

If the related records have pages of their own, you may send a click on a row there. Use `RecordURLFunc` on the manager's table, as [on a list](../tables/layout.md#choosing-what-a-click-does).

### Opening the form in a slide-over

The create, edit, attach and associate dialogs open in the middle of the page. You may open one from the side using `SlideOver`, and set its width using `ModalWidth`:

```go title="admin/customer_orders.go" preview="The form to create an order, in a panel at the side of the page."
HeaderActions(action.NewCreateAction().SlideOver().ModalWidth(schema.WidthLG)).
```

### Exporting and importing

A manager has its own `Export` and `Import`. A file then only has this owner's records. See [exporting](exporting.md) and [importing](importing.md) for their options.

The default header includes the two buttons. If you set `HeaderActions`, add `NewExportAction` and `NewImportAction` to it.

Use `ImportWithExtra` if the import [fills fields](importing.md#asking-for-the-value) that the model doesn't have.

## Running code around a write

A manager has the same [lifecycle hooks](lifecycle-hooks.md) as a resource. They only run for writes made here. For example, you may record who added an order and change the message they see:

```go title="admin/customer_orders.go"
MutateBeforeCreate(func(ctx context.Context, data *form.FormData[models.Order]) error {
	data.Set(&data.Record().UserID, &auth.User[models.User](ctx).ID)

	return nil
}).
CreatedNotificationFunc(func(_ context.Context, o *models.Order) (*halogen.Notification, error) {
	return halogen.NewNotification("Order " + o.Number + " added").Status(schema.StatusSuccess), nil
}).
```

You may also replace a write. The update goes through `SaveRecordFunc`, and the delete through `DeleteRecordFunc`. To change the message after a write, use `CreatedNotificationFunc` and `SavedNotificationFunc`.

### Adding validation rules

Rules on a field work as usual. If a rule depends on the user or the record, return it from `RulesFunc`:

```go title="admin/customer_orders.go"
RulesFunc(func(o *models.Order) *string { return &o.Number },
	func(context.Context, *models.Order) ([]validation.Rule, error) {
		return []validation.Rule{rule.NotIn("TEST")}, nil
	}).
```

### Locking a record's form

You may stop your team from editing some records using `FormLockedFunc`. Return the reason, which appears above the form. A locked record can't be associated or dissociated either:

```go title="admin/customer_orders.go"
FormLockedFunc(func(_ context.Context, o *models.Order) (string, error) {
	if o.Status == models.OrderStatusDelivered {
		return "This order was delivered, so it can't change.", nil
	}

	return "", nil
}).
```

## Available methods

These methods build a relation manager and place it on its owner's pages.

| Option | Method | Does |
|---|---|---|
| Relationship | `NewRelationManager`, `NewHasOneRelationManager` | Choose the related records. |
| Registration | `RelationManagers` | Add managers in the order of their tabs. |
| Fields and columns | `Form`, `FormWithExtra`, `Table` | Build the manager's form and table. |
| Tab | `Title`, `Icon` | Change the title and icon. |
| Count | `BadgeFunc` | Show a badge beside the title. |
| Visibility | `VisibleFunc`, `HiddenOn` | Hide the manager for some owners or on one page. |
| View page | `WithoutReadOnly` | Let your team create, edit and delete from the owner's View page. |
| Loading | `Eager` | Send the table with the page. |
| Group | `NewRelationGroup` | Place several managers in one tab. |
| Form tab | `CombineRelationManagersWithFormTabs` | Make the form the first tab. |
| Record title | `RecordTitleAttribute` | Name a related record in selects and messages. |
| Buttons | `HeaderActions`, `RecordActions`, `ToolbarActions` | Choose the buttons in each place. |
| Attach | `NewAttachAction`, `NewDetachAction`, `NewDetachBulkAction` | Add and remove many-to-many links. |
| Associate | `NewAssociateAction`, `NewDissociateAction`, `NewDissociateBulkAction` | Set and clear the owner's key. |
| Owner's key | Read from the model | Name the columns that associating writes. |
| Choices | `Preload`, `SearchColumns`, `Scope`, `QueryFunc`, `PickFromTable` | Change how your team finds a record. |
| Dialog | `SlideOver`, `ModalWidth` | Change the dialog's position and width. |
| Link form | `JoinRowForm` | Edit the columns of the join table. |
| Link columns | `NewJoinRowTextColumn`, `NewJoinRowIconColumn` | Show the columns of the join table. |
| Create | `CreateFunc`, `CreateRecordFunc` | Replace the write that creates a record. |
| Save and delete | `SaveRecordFunc`, `DeleteRecordFunc` | Replace the write that updates or deletes a record. |
| Messages | `CreatedNotificationFunc`, `SavedNotificationFunc` | Change the message after a write. |
| Files | `Export`, `Import`, `ImportWithExtra` | Export and import this owner's records. |
| Rules | `RulesFunc` | Add validation that depends on the user or the record. |
| Lock | `FormLockedFunc` | Make a record read-only with a reason. |
