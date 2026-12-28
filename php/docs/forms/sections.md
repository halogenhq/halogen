# Sections, Tabs & Wizards

Group fields under a heading, split them into tabs or ask for them step by step.

## Introduction

A section groups fields that belong together under a heading. For example, you may keep a customer's contact details apart from the rest of the form:

```php title="app/Admin/CustomerResource.php" preview="A Contact section with a mail icon and a description above the Email and Phone inputs."
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Section;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
final class CustomerResource extends Resource
{
    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            Section::make('Contact')
                ->description('Where the shop reaches the customer about an order.')
                ->icon(Icon::Mail)
                ->columns(2)
                ->schema([
                    TextInput::make($customer->email)->email()->required(),
                    TextInput::make($customer->phone)->tel()->nullable(),
                ]),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name),
        ]);
    }
}
```

The `description`, `icon` and `columns` are optional. Without columns, each field takes a full row.

If a form has too many sections to scroll through, you may split it into [tabs](#tabs). If your team should answer in a certain order, use a [wizard](#wizard). Sections, tabs and steps only arrange fields. They don't change how the record is saved.

## Changing how a section looks

### Placing the heading beside the fields

On a wide page, you may place the heading to the left of the fields using `aside`:

```php title="app/Admin/CustomerResource.php"
use Halogen\Form\Section;
use Halogen\Form\TextInput;

Section::make('Contact')
    ->description('Where the shop reaches the customer about an order.')
    ->aside()
    ->schema([
        TextInput::make($customer->email)->email()->required(),
        TextInput::make($customer->phone)->tel()->nullable(),
    ]),
```

The fields sit in a card of up to 48rem, and the heading stands beside it on the page. If the section itself is narrower than 48rem, the heading moves above the card.

In such a section, a [toggle](toggle.md) that takes the full width becomes a row of the card, with its switch at the end.

### Saving space

The `compact` method leaves less space around the fields:

```php title="app/Admin/CustomerResource.php" preview="A Contact section with little space around the Email and Phone inputs."
Section::make('Contact')->compact()->schema([
    TextInput::make($customer->email)->email()->required(),
    TextInput::make($customer->phone)->tel()->nullable(),
]),
```

### Making a section less prominent

If a section matters less than the others, give it a quieter background using `secondary`:

```php title="app/Admin/CustomerResource.php" preview="A Contact section on a gray background."
Section::make('Contact')->secondary()->schema([
    TextInput::make($customer->email)->email()->required(),
    TextInput::make($customer->phone)->tel()->nullable(),
]),
```

You may place a section inside another one. The inner section is drawn without a border.

## Folding a section

You may let your team fold a section they don't need using `collapsible`. To keep it folded the next time they open the page, add `persistCollapsed`:

```php title="app/Admin/CustomerResource.php" preview="An open Contact section with an arrow to fold it."
use Halogen\Form\Section;
use Halogen\Form\TextInput;

Section::make('Contact')->collapsible()->persistCollapsed()->schema([
    TextInput::make($customer->email)->email()->required(),
    TextInput::make($customer->phone)->tel()->nullable(),
]),
```

The browser remembers the choice, so it doesn't follow the user to another device.

To start with the section folded, use `collapsed`:

```php title="app/Admin/CustomerResource.php" preview="A folded Contact section showing only its heading."
Section::make('Contact')->collapsed()->schema([
    TextInput::make($customer->email)->email()->required(),
    TextInput::make($customer->phone)->tel()->nullable(),
]),
```

If you call `collapsed` or `persistCollapsed`, you don't need `collapsible` as well. The fields of a folded section are still saved. If one of them has an error, the section opens.

In an [infolist](../infolists/entries.md), a section may also wait to load its values until it scrolls into view, using `lazy`. A form can't use this method. If it does, the panel doesn't start.

## Adding buttons to a section

### Beside the heading

You may place [form actions](form-actions.md) at the end of the heading using `headerActions`:

```php title="app/Admin/OrderResource.php" preview="An Order section with a Copy number button beside its heading."
use Halogen\Action\ClientAction;
use Halogen\Form\Section;
use Halogen\Form\TextInput;

Section::make('Order')
    ->headerActions([ClientAction::copy('Copy number', $order->number)])
    ->schema([
        TextInput::make($order->number)->prefix('#')->required(),
    ]),
```

### Saving one section

The `footerActions` method places actions below the fields. Add `SaveSectionAction` there to save the section by itself:

```php title="app/Admin/OrderResource.php"
use Halogen\Action\SaveSectionAction;
use Halogen\Form\Select;

Section::make('Status')->footerActions([SaveSectionAction::make()])->schema([
    Select::enum($order->status),
]),
```

The button only appears on the edit page. Changes elsewhere in the form stay there, unsaved. To see the button and what happens on the server, read [saving one section](../resources/editing-records.md#saving-one-section).

## Framing fields without a heading

For a small group, a `Fieldset` draws a frame with a label on it. By default, its fields are in two columns. You may choose another number using `columns`:

```php title="app/Admin/CustomerResource.php" preview="The Email and Phone inputs side by side in a frame labeled Contact."
use Halogen\Form\Fieldset;
use Halogen\Form\TextInput;

Fieldset::make('Contact')->schema([
    TextInput::make($customer->email)->email()->required(),
    TextInput::make($customer->phone)->tel()->nullable(),
]),
```

To keep the label without the frame, use `withoutBorder`:

```php title="app/Admin/CustomerResource.php" preview="The label Contact above the Email and Phone inputs, with no frame."
Fieldset::make('Contact')->withoutBorder()->schema([
    TextInput::make($customer->email)->email()->required(),
    TextInput::make($customer->phone)->tel()->nullable(),
]),
```

Screen readers read the label when someone enters the group. If you need neither a label nor a frame, use a [group](layout.md#grouping-fields).

## Editing one related record

A form may also edit a record that belongs to this one. In this example, the order's form holds the fields of its customer:

```php title="app/Admin/OrderResource.php" preview="An order number above the name, email and phone of its customer."
use Halogen\Eloquent\Columns;
use Halogen\Form\Group;
use Halogen\Form\TextInput;

TextInput::make($order->number)->prefix('#')->required()->unique(),
Group::belongsTo($order->customer, fn (Columns $customer): array => [
    TextInput::make($customer->name)->required()->maxLength(255),
    TextInput::make($customer->email)->email()->required()->unique(),
    TextInput::make($customer->phone)->tel()->nullable()->maxLength(32),
])->columns(2),
```

Use `Group::belongsTo` when the order holds the customer's key, and `Group::hasOne` when the related record holds the key. A `Fieldset` has both constructors too, and its label is the name of the relationship. You may change that name using `label`.

The function of a [live field](conditional-fields.md#live-fields) inside the group may read and change the fields of the customer, and those of the order too.

Halogen saves both records in one transaction. If one of them fails, neither is written. The events of the customer model run, but the [hooks](../resources/lifecycle-hooks.md) of the customer's resource don't.

If the order has no customer yet, saving the form creates one. Halogen never deletes the related record. To edit several related records, use a [repeater](repeater.md#editing-related-records).

### Who may edit the related record

The related model needs a resource in the same panel, and the policy of that resource applies:

- If someone may not update customers, they see these fields but can't change them.
- If they may not view customers, the fields are hidden. They are also hidden if the order has no customer and the user may not create one.
- If the customer is in the [trash](../resources/deleting-records.md), the fields are hidden until someone restores them.

An error on a related field has the name of the relationship in front, as in `customer.email`. If another user gives the order a different customer while the form is open, Halogen reports a conflict and writes nothing.

### What a related record can't hold

The panel doesn't start if the fields of a related record include:

- another related record
- a field with `distinct`
- a [form action](form-actions.md)
- a select that creates or edits records, or picks them from a table
- a `MorphToSelect`
- a wizard step with `afterValidation`

The layout holds only the fields that its closure returns. Put the order's own fields in another layout instead of calling `schema`. A has-one relationship that uses `ofMany` isn't accepted either.

Only the create and edit pages of a resource may hold a related record. The modal of an action, a relation manager and the items of a list can't.

You also can't disable the related record's fields together with one condition. Disable each field instead.

## Tabs

Tabs show one group of fields at a time. Pass them to `Tabs::make` as a list. Give `Tab::make` a label, and pass the fields to `schema`:

```php title="app/Admin/ProductResource.php" preview="Details and Pricing tabs with icons, open on the name and keywords of a product."
use Halogen\Form\Tab;
use Halogen\Form\Tabs;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Schema\Icon;

Tabs::make([
    Tab::make('Details')->icon(Icon::Info)->schema([
        TextInput::make($product->name)->required(),
        Textarea::make($product->keywords)->nullable(),
    ]),
    Tab::make('Pricing')->icon(Icon::Tag)->columns(2)->schema([
        TextInput::make($product->price)->prefix('$')->required(),
        TextInput::make($product->cost)->prefix('$')->nullable(),
    ]),
]),
```

Saving the form saves every tab. If a value is invalid, the form opens the tab that holds it and focuses the field. The label of each tab shows its number of errors.

The page's address holds the open tab, so you may share a link to it. The name in the address is the tab's English label, in small letters with dashes between the words. For example, "Search engines" becomes `?tab=search-engines`. If you translate the label with `__()`, name the tab yourself, as in `key('search-engines')`, so the link works in every language.

### Opening on another tab

By default, a form opens on its first tab. You may choose another one using `activeTab`, counting from one:

```php title="app/Admin/ProductResource.php" preview="Details and Pricing tabs open on Pricing."
Tabs::make([
    Tab::make('Details')->schema([TextInput::make($product->name)]),
    Tab::make('Pricing')->schema([TextInput::make($product->price)->prefix('$')->required()]),
])->activeTab(2),
```

To open the tab that each user last used, call `persistTab`:

```php title="app/Admin/ProductResource.php"
Tabs::make([
    Tab::make('Details')->schema([TextInput::make($product->name)]),
    Tab::make('Pricing')->schema([TextInput::make($product->price)->prefix('$')->required()]),
])->persistTab(),
```

The browser remembers one tab for the whole resource, not one for each record. A tab named in the address comes first, then the remembered one, then the one you chose.

### Showing a badge on a tab

You may add a short text to a tab using `badge`. The badge is gray unless you set `badgeColor`:

```php title="app/Admin/ProductResource.php" preview="A Details tab with a green Public badge."
use Halogen\Schema\Color;

Tabs::make([
    Tab::make('Details')->badge('Public')->badgeColor(Color::Success)->schema([
        TextInput::make($product->name),
    ]),
]),
```

If the tab holds a list of related records, you may show how many there are using `badgeCount`:

```php title="app/Admin/OrderResource.php" preview="An Items tab with a badge of 2 above two order items."
use Halogen\Eloquent\Columns;
use Halogen\Form\Repeater;
use Halogen\Form\Select;

Tabs::make([
    Tab::make('Items')->badgeCount($order->items)->schema([
        Repeater::hasMany($order->items, fn (Columns $item): array => [
            Select::relationship($item->product->name)->label('Product')->required(),
            TextInput::make($item->quantity)->required(),
            TextInput::make($item->unit_price)->prefix('$')->required(),
        ]),
    ]),
]),
```

The number changes as someone adds or removes an item. While a tab has errors, their number replaces the badge.

### Placing the tabs beside the fields

If you have many tabs, you may list them to the left of the fields using `vertical`:

```php title="app/Admin/ProductResource.php"
Tabs::make([
    Tab::make('Details')->schema([TextInput::make($product->name)]),
    Tab::make('Pricing')->schema([TextInput::make($product->price)->prefix('$')->required()]),
])->vertical(),
```

On a small screen, they return to a row above the fields.

### Removing the box around the tabs

Tabs sit in a box of their own. You may remove it using `withoutContainer`:

```php title="app/Admin/ProductResource.php" preview="Details and Pricing tabs directly on the page, without a box."
Tabs::make([
    Tab::make('Details')->schema([TextInput::make($product->name)]),
    Tab::make('Pricing')->schema([TextInput::make($product->price)->prefix('$')->required()]),
])->withoutContainer(),
```

### Showing a tab to some users only

A tab has the same [visibility methods](layout.md#showing-or-hiding-a-layout) as any layout. In this example, only admins see the total of an order:

```php title="app/Admin/OrderResource.php"
use Halogen\Form\Form;

public function form(Columns $order): Form
{
    return Form::make([
        Tabs::make([
            Tab::make('Order')->schema([
                TextInput::make($order->number)->required(),
            ]),
            Tab::make('Totals')->visibleFor('viewTotal')->schema([
                TextInput::make($order->total)->prefix('$')->required()->default(0),
            ]),
        ]),
    ]);
}
```

```php title="app/Policies/OrderPolicy.php"
use App\Models\User;

public function viewTotal(User $user): bool
{
    return $user->isAdmin();
}
```

The default is for the admin's create page. When someone else creates an order, Halogen saves neither the field nor its default. Set the total in a [hook](../resources/lifecycle-hooks.md#change-the-forms-values-before-theyre-written) too, or the database refuses the order.

## Wizard

A wizard asks for the fields in steps, and nobody can move on until the current step is valid. Pass them to `Wizard::make` as a list, with a label for `Step::make` and the fields in `schema`:

```php title="app/Admin/OrderResource.php" preview="Step 1 of 2, Customer, with a customer select, a country and a Next button."
use Halogen\Form\Select;
use Halogen\Form\Step;
use Halogen\Form\TextInput;
use Halogen\Form\Wizard;
use Halogen\Schema\Icon;

Wizard::make([
    Step::make('Customer')
        ->description('Who the order is for, and where it ships.')
        ->icon(Icon::User)
        ->schema([
            Select::relationship($order->customer->name)->label('Customer')->required(),
            TextInput::make($order->shipping_country)->required(),
        ]),
    Step::make('Review')->icon(Icon::Receipt)->columns(2)->schema([
        TextInput::make($order->number)->prefix('#')->required(),
        TextInput::make($order->total)->prefix('$')->required(),
    ]),
])->submitLabel('Place order'),
```

The **Next** button checks the step on the server and saves nothing. If the step has no fields, or if the form is [locked](conditional-fields.md#locking-the-whole-form), the next step opens without a check.

The last step has the button that saves the form. You may change its text using `submitLabel`. The whole form is checked once more at that point, and the wizard returns to a step that has an error.

A step may have a `description`, an `icon` and `columns`. On a wide page, the steps are listed above the fields. On a narrow one, the user sees "Step 1 of 2".

A few things differ from other forms:

- The page's address holds the open step, as in `?step=review`. The name comes from the label, as it does for a tab. A step has the `key` method too.
- A step hidden by a [condition](conditional-fields.md) is left out.
- The View page shows all the steps below each other.
- There is no keyboard shortcut to save, and no bar for unsaved changes.

### Letting users skip steps

Going through every step is slow when your team only wants to change one value of an existing order. The `skippableOn` method lets them open any step on the pages you name:

```php title="app/Admin/OrderResource.php" preview="Step 2 of 2, Review, with the total of an order and a Back button."
use Halogen\Schema\Operation;

Wizard::make([
    Step::make('Customer')->schema([
        Select::relationship($order->customer->name)->label('Customer')->required(),
    ]),
    Step::make('Review')->schema([
        TextInput::make($order->total)->prefix('$')->required(),
    ]),
])
    ->skippableOn(Operation::Edit)
    ->startOnStep(2)
    ->completedIcon(Icon::CircleCheck),
```

To allow it on every page, use `skippable`. The steps they skip are still checked when the form is saved.

This example also opens on the second step, using `startOnStep`. Steps count from one, and a step named in the address comes first. To change the check mark of a finished step, use `completedIcon`.

### Running code after a step

You may run your own code once a step is valid, before the next one opens. In this example, choosing a customer fills in the country to ship to:

```php title="app/Admin/OrderResource.php"
use App\Models\Customer;
use Halogen\Form\FormState;

Wizard::make([
    Step::make('Customer')
        ->schema([
            Select::relationship($order->customer->name)->label('Customer')->required(),
        ])
        ->afterValidation(fn (FormState $state) => $state->set(
            $order->shipping_country,
            Customer::query()->find($state->get($order->customer_id))?->country,
        )),
    Step::make('Shipping')->schema([
        TextInput::make($order->shipping_country)->required(),
    ]),
]),
```

The function receives the values of the form and may change them. To stop on this step, throw a `ValidationException` that names the field with the wrong value.

:::warning
The function doesn't run for a step that someone skips. Put rules on the [fields](validation.md) instead.
:::

You may use it in the form of a resource or a relation manager, on a page that saves its form and in the modal of an action. A step among the fields of a [related record](#edit-one-related-record) can't use it.

## Available methods

These methods are for sections, fieldsets and related records:

| Option | Method | Does |
|---|---|---|
| Section | `Section::make`, `schema` | Group fields under a heading. |
| Heading | `description`, `icon` | Explain the section. |
| Columns | `columns` | Place the fields side by side. |
| Position | `aside` | Place the heading beside the fields. |
| Look | `compact`, `secondary` | Save space, or use a quieter background. |
| Folding | `collapsible`, `collapsed`, `persistCollapsed` | Fold the section and remember it. |
| Buttons | `headerActions`, `footerActions` | Add actions above or below the fields. |
| Save one section | `SaveSectionAction` | Save the section by itself. |
| Loading | `lazy` | Load an [infolist section](../infolists/entries.md) when it comes into view. |
| Fieldset | `Fieldset::make`, `withoutBorder` | Put a frame or only a label around fields. |
| Related record | `belongsTo`, `hasOne`, `label` | Edit the fields of one related record. |

These are for tabs:

| Option | Method | Does |
|---|---|---|
| Tabs | `Tabs::make` | Split a form into tabs. |
| Tab | `Tab::make`, `schema`, `icon`, `columns` | Add a tab and its fields. |
| Name in the address | `key` | Name a tab or a step whose label is translated. |
| Opening | `activeTab`, `persistTab` | Choose or remember the open tab. |
| Badge | `badge`, `badgeColor`, `badgeCount` | Show a text or a number on a tab. |
| Look | `vertical`, `withoutContainer` | List the tabs on the left, or remove the box. |

These are for wizards:

| Option | Method | Does |
|---|---|---|
| Wizard | `Wizard::make` | Ask for fields in steps. |
| Step | `Step::make`, `schema`, `description`, `icon`, `columns` | Add a step and its fields. |
| Skipping | `skippable`, `skippableOn` | Let users open any step. |
| Opening | `startOnStep` | Choose the first step shown. |
| Labels | `submitLabel`, `completedIcon` | Change the save button and the check mark. |
| Code | `afterValidation` | Run code once a step is valid. |

Sections, fieldsets and tabs also have the methods of [any layout](layout.md#available-methods), such as `inlineLabel` and `visibleWhen`. A section also has `withoutGrow`.
