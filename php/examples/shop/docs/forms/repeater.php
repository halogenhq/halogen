<?php

declare(strict_types=1);

use App\Admin\Items\Address;
use App\Admin\Items\Link;
use App\Admin\Items\Tip;
use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\OrderItem;
use App\Models\Product;
use App\Models\Supplier;
use App\Models\Supply;
use Docs\Forms\Repeater\CustomerResource;
use Docs\Models\Guide;
use Halogen\Action\ClientAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\FormState;
use Halogen\Form\Repeater;
use Halogen\Form\Select;
use Halogen\Form\TableColumn;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Schema\Alignment;

$category = new Columns(Category::class);
$customer = new Columns(Customer::class);
$guide = new Columns(Guide::class);
$order = new Columns(Order::class);
$supplier = new Columns(Supplier::class);

return [
    'forms/repeater/1' => (new CustomerResource)->form($customer),
    'forms/repeater/columns' => Form::make([
        // #region forms/repeater/columns
        Repeater::make($customer->addresses, Address::class, Address::fields(...))->columns(2),
        // #endregion forms/repeater/columns
    ]),
    'forms/repeater/8' => Form::make([
        // #region forms/repeater/8
        Repeater::make($customer->addresses, Address::class, Address::fields(...))
            ->itemLabel(fn (Columns $address) => $address->label)
            ->grid(2),
        // #endregion forms/repeater/8
    ]),
    'forms/repeater/10' => Form::make([
        // #region forms/repeater/10
        Repeater::make($customer->addresses, Address::class, Address::fields(...))
            ->itemLabel(fn (Columns $address) => $address->label)
            ->compact(),
        // #endregion forms/repeater/10
    ]),
    'forms/repeater/11' => Form::make([
        // #region forms/repeater/11
        Repeater::make($customer->addresses, Address::class, Address::fields(...))
            ->itemLabel(fn (Columns $address) => $address->label),
        // #endregion forms/repeater/11
    ]),
    'forms/repeater/12' => Form::make([
        // #region forms/repeater/12
        Repeater::make($customer->addresses, Address::class, Address::fields(...))
            ->itemLabel(fn (Columns $address) => $address->label)
            ->itemNumbers(),
        // #endregion forms/repeater/12
    ]),
    'forms/repeater/14' => Form::make([
        // #region forms/repeater/14
        Repeater::make($customer->addresses, Address::class, Address::fields(...))
            ->itemLabel(fn (Columns $address) => $address->label)
            ->addActionLabel('Add address'),
        // #endregion forms/repeater/14
    ]),
    'forms/repeater/16' => Form::make([
        // #region forms/repeater/16
        Repeater::make($customer->addresses, Address::class, Address::fields(...))
            ->itemLabel(fn (Columns $address) => $address->label)
            ->addBetween(),
        // #endregion forms/repeater/16
    ]),
    'forms/repeater/17' => Form::make([
        // #region forms/repeater/17
        Repeater::make($customer->addresses, Address::class, Address::fields(...))
            ->itemLabel(fn (Columns $address) => $address->label)
            ->minItems(1)
            ->maxItems(2),
        // #endregion forms/repeater/17
    ]),
    'forms/repeater/default-items' => Form::make([
        // #region forms/repeater/default-items
        Repeater::make($customer->addresses, Address::class, Address::fields(...))
            ->itemLabel(fn (Columns $address) => $address->label)
            ->defaultItems(2),
        // #endregion forms/repeater/default-items
    ]),
    'forms/repeater/processing' => Form::make([
        // #region forms/repeater/processing
        Repeater::make($customer->addresses, Address::class, Address::fields(...))
            ->itemLabel(fn (Columns $address) => $address->label)
            ->maxItemsForProcessing(1_000),
        // #endregion forms/repeater/processing
    ]),
    'forms/repeater/19' => Form::make([
        // #region forms/repeater/19
        Repeater::make($customer->addresses, Address::class, Address::fields(...))
            ->itemLabel(fn (Columns $address) => $address->label)
            ->cloneable(),
        // #endregion forms/repeater/19
    ]),
    'forms/repeater/20' => Form::make([
        // #region forms/repeater/20
        Repeater::make($customer->addresses, Address::class, Address::fields(...))
            ->itemLabel(fn (Columns $address) => $address->label)
            ->collapsible(),
        // #endregion forms/repeater/20
    ]),
    'forms/repeater/21' => Form::make([
        // #region forms/repeater/21
        Repeater::make($customer->addresses, Address::class, Address::fields(...))
            ->itemLabel(fn (Columns $address) => $address->label)
            ->collapsed(),
        // #endregion forms/repeater/21
    ]),
    'forms/repeater/22' => Form::make([
        // #region forms/repeater/22
        Repeater::make($customer->addresses, Address::class, Address::fields(...))
            ->itemLabel(fn (Columns $address) => $address->label)
            ->withoutAdding()
            ->withoutDeleting(),
        // #endregion forms/repeater/22
    ]),
    'forms/repeater/24' => Form::make([
        // #region forms/repeater/24
        Repeater::make($customer->addresses, Address::class, Address::fields(...))
            ->itemLabel(fn (Columns $address) => $address->label)
            ->requiresDeleteConfirmation(),
        // #endregion forms/repeater/24
    ]),
    'forms/repeater/25' => Form::make([
        // #region forms/repeater/25
        Repeater::make($customer->addresses, Address::class, Address::fields(...))
            ->itemLabel(fn (Columns $address) => $address->label)
            ->extraItemActions(fn (Columns $address): array => [
                ClientAction::copy('Copy street', $address->street),
            ]),
        // #endregion forms/repeater/25
    ]),
    'forms/repeater/26' => Form::make([
        // #region forms/repeater/26
        Repeater::make($customer->addresses, Address::class, Address::fields(...))
            ->itemLabel(fn (Columns $address) => $address->label)
            ->withoutReordering(),
        // #endregion forms/repeater/26
    ]),
    'forms/repeater/27' => Form::make([
        // #region forms/repeater/27
        Repeater::make($customer->addresses, Address::class, Address::fields(...))
            ->itemLabel(fn (Columns $address) => $address->label)
            ->withoutReorderingButtons(),
        // #endregion forms/repeater/27
    ]),
    'forms/repeater/distinct' => Form::make([
        // #region forms/repeater/distinct
        Repeater::make($customer->addresses, Address::class, fn (Columns $address): array => [
            TextInput::make($address->label)->required()->distinct(),
            TextInput::make($address->street)->required(),
            TextInput::make($address->city)->required(),
            TextInput::make($address->country)->required(),
            Toggle::make($address->primary)->distinct(),
        ]),
        // #endregion forms/repeater/distinct
    ]),
    'forms/repeater/9' => Form::make([
        // #region forms/repeater/9
        Repeater::make($guide->tips, Tip::class, fn (Columns $tip): array => [
            TextInput::make($tip->text)->hiddenLabel()->required(),
        ])->simple(),
        // #endregion forms/repeater/9
    ]),
    'forms/repeater/7' => Form::make([
        // #region forms/repeater/7
        Repeater::make($guide->links, Link::class, fn (Columns $link): array => [
            TextInput::make($link->label)->required(),
            TextInput::make($link->url)->url()->required(),
            Toggle::make($link->new_tab),
        ])->table([
            TableColumn::make('Label'),
            TableColumn::make('Address'),
            TableColumn::make('New tab'),
        ]),
        // #endregion forms/repeater/7
    ]),
    'forms/repeater/table-columns' => Form::make([
        // #region forms/repeater/table-columns
        Repeater::make($guide->links, Link::class, fn (Columns $link): array => [
            TextInput::make($link->label)->required(),
            TextInput::make($link->url)->url()->required(),
            Toggle::make($link->new_tab),
        ])->table([
            TableColumn::make('Label')->markAsRequired()->width('10rem'),
            TableColumn::make('Address')->hiddenHeaderLabel(),
            TableColumn::make('Open in another tab')
                ->wrapHeader()
                ->alignment(Alignment::Center)
                ->width('6rem'),
        ]),
        // #endregion forms/repeater/table-columns
    ]),
    'forms/repeater/28' => Form::make([
        // #region forms/repeater/28
        Repeater::hasMany($order->items, fn (Columns $item): array => [
            Select::relationship($item->product->name)->searchable()->required(),
            TextInput::make($item->quantity)->required()->minValue(1),
            TextInput::make($item->unit_price)->prefix('$')->required()->minValue(0),
        ])
            ->table([
                TableColumn::make('Product')->markAsRequired(),
                TableColumn::make('Quantity')->markAsRequired()->width('8rem'),
                TableColumn::make('Unit price')->markAsRequired()->width('10rem'),
            ])
            ->label('Items')
            ->addActionLabel('Add item'),
        // #endregion forms/repeater/28
    ]),
    'forms/repeater/29' => Form::make([
        // #region forms/repeater/29
        Repeater::hasMany($customer->orders, fn (Columns $order): array => [
            TextInput::make($order->number)->required()->maxLength(20),
            TextInput::make($order->total)->prefix('$')->required()->minValue(0),
            TextInput::make($order->shipping_country)->required()->maxLength(100),
            DateTimePicker::make($order->placed_at)->required(),
            Repeater::hasMany($order->items, fn (Columns $item): array => [
                Select::relationship($item->product->name)->label('Product')->required(),
                TextInput::make($item->quantity)->required()->minValue(1),
                TextInput::make($item->unit_price)->prefix('$')->required()->minValue(0),
            ])->columnSpanFull(),
        ])->columns(2),
        // #endregion forms/repeater/29
    ]),
    'forms/repeater/30' => Form::make([
        // #region forms/repeater/30
        Repeater::hasMany($category->products, fn (Columns $product): array => [
            TextInput::make($product->name)->required()->maxLength(255),
            FileUpload::make($product->manual)
                ->disk('public')
                ->directory('manuals')
                ->acceptedFileTypes('application/pdf'),
        ])
            ->label('Manuals')
            ->withoutAdding()
            ->withoutDeleting(),
        // #endregion forms/repeater/30
    ]),
    'forms/repeater/join-rows' => Form::make([
        // #region forms/repeater/join-rows
        Repeater::belongsToMany($supplier->products->name, Supply::class, fn (Columns $supply): array => [
            Toggle::make($supply->preferred),
            TextInput::make($supply->lead_time_days)->nullable()->suffix('days')->minValue(1),
        ])
            ->relatedLabel('Product')
            ->columns(2),
        // #endregion forms/repeater/join-rows
    ]),
    'forms/expressions/live-fields-3' => Form::make([
        // #region forms/expressions/live-fields-3
        Repeater::hasMany($order->items, fn (Columns $item): array => [
            Select::relationship($item->product->name)
                ->required()
                // A line starts at its product's price, which the team can lower for a discount.
                ->afterStateUpdated(fn (FormState $state) => $state->set(
                    $item->unit_price,
                    Product::query()->find($state->get($item->product_id))?->price,
                )),
            TextInput::make($item->quantity)->required()->minValue(1),
            TextInput::make($item->unit_price)->prefix('$')->required(),
        ]),
        // #endregion forms/expressions/live-fields-3
    ]),
    'forms/expressions/running-total' => Form::make([
        // #region forms/expressions/running-total
        Repeater::hasMany($order->items, fn (Columns $item): array => [
            Select::relationship($item->product->name)->required(),
            TextInput::make($item->quantity)->required()->minValue(1),
            TextInput::make($item->unit_price)->prefix('$')->required(),
        ])
            ->table([TableColumn::make('Product'), TableColumn::make('Quantity'), TableColumn::make('Unit price')])
            ->liveDebounced(500)
            ->afterStateUpdated(fn (FormState $state) => $state->set(
                $order->total,
                $state->items($order->items)
                    ->sum(fn (OrderItem $item): float => $item->quantity * $item->unit_price),
            )),
        TextInput::make($order->total)->prefix('$')->default(0)->readOnly(),
        // #endregion forms/expressions/running-total
    ]),
    'forms/expressions/fill-items' => Form::make([
        // #region forms/expressions/fill-items
        TextInput::make($customer->country)->required()->afterStateUpdated(
            fn (FormState $state) => $state->eachItemIn(
                $customer->addresses,
                Address::class,
                fn (FormState $item, Columns $address) => $item->get($address->country)
                    ?? $item->set($address->country, $state->get($customer->country)),
            ),
        )->liveOnBlur(),
        Repeater::make($customer->addresses, Address::class, Address::fields(...)),
        // #endregion forms/expressions/fill-items
    ]),
    'forms/expressions/add-items' => Form::make([
        // #region forms/expressions/add-items
        Select::relationship($order->customer->name)
            ->required()
            ->afterStateUpdated(function (FormState $state) use ($order): void {
                $last = Order::query()
                    ->where('customer_id', $state->get($order->customer_id))
                    ->latest('placed_at')
                    ->first();
                if ($last === null) {
                    return;
                }

                $state->removeItems(
                    $order->items,
                    fn (FormState $line, Columns $item): bool => $line->get($item->product_id) === null,
                );
                if ($state->items($order->items)->isNotEmpty()) {
                    return;
                }
                foreach ($last->items as $sold) {
                    $state->addItem(
                        $order->items,
                        fn (FormState $line, Columns $item) => $line
                            ->set($item->product_id, $sold->product_id)
                            ->set($item->unit_price, $sold->unit_price),
                    );
                }
            }),
        Repeater::hasMany($order->items, fn (Columns $item): array => [
            Select::relationship($item->product->name)->required(),
            TextInput::make($item->quantity)->required()->default(1),
            TextInput::make($item->unit_price)->prefix('$')->required(),
        ]),
        // #endregion forms/expressions/add-items
    ]),
];
