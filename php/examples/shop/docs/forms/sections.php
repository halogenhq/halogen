<?php

declare(strict_types=1);

use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Halogen\Action\ClientAction;
use Halogen\Action\SaveSectionAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\Fieldset;
use Halogen\Form\Form;
use Halogen\Form\FormState;
use Halogen\Form\Group;
use Halogen\Form\Repeater;
use Halogen\Form\Section;
use Halogen\Form\Select;
use Halogen\Form\Step;
use Halogen\Form\Tab;
use Halogen\Form\Tabs;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\Wizard;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;

$customer = new Columns(Customer::class);
$order = new Columns(Order::class);
$product = new Columns(Product::class);

return [
    'forms/sections/1' => Form::make([
        // #region forms/sections/1
        Section::make('Contact')
            ->description('Where the shop reaches the customer about an order.')
            ->icon(Icon::Mail)
            ->columns(2)
            ->schema([
                TextInput::make($customer->email)->email()->required(),
                TextInput::make($customer->phone)->tel()->nullable(),
            ]),
        // #endregion forms/sections/1
    ]),
    'forms/sections/4' => Form::make([
        // #region forms/sections/4
        Section::make('Contact')
            ->description('Where the shop reaches the customer about an order.')
            ->aside()
            ->schema([
                TextInput::make($customer->email)->email()->required(),
                TextInput::make($customer->phone)->tel()->nullable(),
            ]),
        // #endregion forms/sections/4
    ]),
    'forms/sections/5' => Form::make([
        // #region forms/sections/5
        Section::make('Contact')->compact()->schema([
            TextInput::make($customer->email)->email()->required(),
            TextInput::make($customer->phone)->tel()->nullable(),
        ]),
        // #endregion forms/sections/5
    ]),
    'forms/sections/6' => Form::make([
        // #region forms/sections/6
        Section::make('Contact')->secondary()->schema([
            TextInput::make($customer->email)->email()->required(),
            TextInput::make($customer->phone)->tel()->nullable(),
        ]),
        // #endregion forms/sections/6
    ]),
    'forms/sections/7' => Form::make([
        // #region forms/sections/7
        Section::make('Contact')->collapsible()->persistCollapsed()->schema([
            TextInput::make($customer->email)->email()->required(),
            TextInput::make($customer->phone)->tel()->nullable(),
        ]),
        // #endregion forms/sections/7
    ]),
    'forms/sections/8' => Form::make([
        // #region forms/sections/8
        Section::make('Contact')->collapsed()->schema([
            TextInput::make($customer->email)->email()->required(),
            TextInput::make($customer->phone)->tel()->nullable(),
        ]),
        // #endregion forms/sections/8
    ]),
    'forms/sections/header-actions' => Form::make([
        // #region forms/sections/header-actions
        Section::make('Order')
            ->headerActions([ClientAction::copy('Copy number', $order->number)])
            ->schema([
                TextInput::make($order->number)->prefix('#')->required(),
            ]),
        // #endregion forms/sections/header-actions
    ]),
    'forms/sections/14' => Form::make([
        // #region forms/sections/14
        Section::make('Status')->footerActions([SaveSectionAction::make()])->schema([
            Select::enum($order->status),
        ]),
        // #endregion forms/sections/14
    ]),
    'forms/sections/9' => Form::make([
        // #region forms/sections/9
        Fieldset::make('Contact')->schema([
            TextInput::make($customer->email)->email()->required(),
            TextInput::make($customer->phone)->tel()->nullable(),
        ]),
        // #endregion forms/sections/9
    ]),
    'forms/sections/10' => Form::make([
        // #region forms/sections/10
        Fieldset::make('Contact')->withoutBorder()->schema([
            TextInput::make($customer->email)->email()->required(),
            TextInput::make($customer->phone)->tel()->nullable(),
        ]),
        // #endregion forms/sections/10
    ]),
    'forms/sections/15' => Form::make([
        // #region forms/sections/15
        TextInput::make($order->number)->prefix('#')->required()->unique(),
        Group::belongsTo($order->customer, fn (Columns $customer): array => [
            TextInput::make($customer->name)->required()->maxLength(255),
            TextInput::make($customer->email)->email()->required()->unique(),
            TextInput::make($customer->phone)->tel()->nullable()->maxLength(32),
        ])->columns(2),
        // #endregion forms/sections/15
    ]),
    'forms/sections/tabs-1' => Form::make([
        // #region forms/sections/tabs-1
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
        // #endregion forms/sections/tabs-1
    ]),
    'forms/sections/tabs-3' => Form::make([
        // #region forms/sections/tabs-3
        Tabs::make([
            Tab::make('Details')->schema([TextInput::make($product->name)]),
            Tab::make('Pricing')->schema([TextInput::make($product->price)->prefix('$')->required()]),
        ])->activeTab(2),
        // #endregion forms/sections/tabs-3
    ]),
    'forms/sections/tabs-persist' => Form::make([
        // #region forms/sections/tabs-persist
        Tabs::make([
            Tab::make('Details')->schema([TextInput::make($product->name)]),
            Tab::make('Pricing')->schema([TextInput::make($product->price)->prefix('$')->required()]),
        ])->persistTab(),
        // #endregion forms/sections/tabs-persist
    ]),
    'forms/sections/tabs-2' => Form::make([
        // #region forms/sections/tabs-2
        Tabs::make([
            Tab::make('Details')->schema([TextInput::make($product->name)]),
            Tab::make('Pricing')->schema([TextInput::make($product->price)->prefix('$')->required()]),
        ])->vertical(),
        // #endregion forms/sections/tabs-2
    ]),
    'forms/sections/tabs-4' => Form::make([
        // #region forms/sections/tabs-4
        Tabs::make([
            Tab::make('Details')->schema([TextInput::make($product->name)]),
            Tab::make('Pricing')->schema([TextInput::make($product->price)->prefix('$')->required()]),
        ])->withoutContainer(),
        // #endregion forms/sections/tabs-4
    ]),
    'forms/sections/tabs-7' => Form::make([
        // #region forms/sections/tabs-7
        Tabs::make([
            Tab::make('Details')->badge('Public')->badgeColor(Color::Success)->schema([
                TextInput::make($product->name),
            ]),
        ]),
        // #endregion forms/sections/tabs-7
    ]),
    'forms/sections/tabs-8' => Form::make([
        // #region forms/sections/tabs-8
        Tabs::make([
            Tab::make('Items')->badgeCount($order->items)->schema([
                Repeater::hasMany($order->items, fn (Columns $item): array => [
                    Select::relationship($item->product->name)->label('Product')->required(),
                    TextInput::make($item->quantity)->required(),
                    TextInput::make($item->unit_price)->prefix('$')->required(),
                ]),
            ]),
        ]),
        // #endregion forms/sections/tabs-8
    ]),
    'forms/sections/wizard-1' => Form::make([
        // #region forms/sections/wizard-1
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
        // #endregion forms/sections/wizard-1
    ]),
    'forms/sections/wizard-2' => Form::make([
        // #region forms/sections/wizard-2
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
        // #endregion forms/sections/wizard-2
    ]),
    'forms/sections/wizard-3' => Form::make([
        // #region forms/sections/wizard-3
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
        // #endregion forms/sections/wizard-3
    ]),
];
