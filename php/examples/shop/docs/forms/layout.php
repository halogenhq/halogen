<?php

declare(strict_types=1);

use App\Admin\Items\Address;
use App\Enums\OrderStatus;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Docs\Forms\Layout\CustomerResource;
use Halogen\Action\ClientAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\Callout;
use Halogen\Form\EmptyState;
use Halogen\Form\Flex;
use Halogen\Form\Form;
use Halogen\Form\FusedGroup;
use Halogen\Form\Grid;
use Halogen\Form\Group;
use Halogen\Form\Icon as IconNote;
use Halogen\Form\Image;
use Halogen\Form\Repeater;
use Halogen\Form\Section;
use Halogen\Form\Select;
use Halogen\Form\Text;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Form\UnorderedList;
use Halogen\Schema\Color;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;
use Halogen\Schema\Status;
use Halogen\Schema\Width;

use function Halogen\Form\field;

$customer = new Columns(Customer::class);
$order = new Columns(Order::class);
$product = new Columns(Product::class);

return [
    'forms/layout/grid-and-flex-1' => (new CustomerResource)->form($customer),
    'forms/layout/compose-2' => (function () use ($order): Form {
        // #region forms/layout/compose-2
        return Form::make([
            TextInput::make($order->number)->prefix('#')->required()->columnSpan(1),
            TextInput::make($order->total)->prefix('$')->required()->columnSpan(1),
            TextInput::make($order->shipping_country)->required()->columnSpan(1),
            Textarea::make($order->notes)->nullable()->rows(3)->columnSpanFull(),
        ])->columns(3);
        // #endregion forms/layout/compose-2
    })(),
    'forms/layout/compose-3' => Form::make([
        // #region forms/layout/compose-3
        Grid::make()->columns(['default' => 1, 'sm' => 2, 'xl' => 4])->schema([
            TextInput::make($customer->name)->required(),
            TextInput::make($customer->email)->email()->required(),
            TextInput::make($customer->phone)->tel()->nullable(),
            TextInput::make($customer->country)->required(),
        ]),
        // #endregion forms/layout/compose-3
    ]),
    'forms/layout/grid-and-flex-4' => Form::make([
        // #region forms/layout/grid-and-flex-4
        Flex::make()->from(ContainerSize::Md)->schema([
            Section::make('Details')->schema([
                TextInput::make($product->name)->required(),
                TextInput::make($product->price)->prefix('$')->required(),
            ]),
            Section::make('Status')->withoutGrow()->schema([
                Toggle::make($product->featured),
            ]),
        ]),
        // #endregion forms/layout/grid-and-flex-4
    ]),
    'forms/layout/fused-group-1' => Form::make([
        // #region forms/layout/fused-group-1
        FusedGroup::make('Region and country')->columns(3)->schema([
            TextInput::make($customer->region)->nullable(),
            TextInput::make($customer->country)->required()->columnSpan(2),
        ]),
        // #endregion forms/layout/fused-group-1
    ]),
    'forms/layout/compose-5' => Form::make([
        // #region forms/layout/compose-5
        Section::make('Contact')->inlineLabel()->schema([
            TextInput::make($customer->email)->email()->required(),
            TextInput::make($customer->phone)->tel()->nullable(),
        ]),
        // #endregion forms/layout/compose-5
    ]),
    'forms/layout/compose-6' => (function () use ($customer): Form {
        // #region forms/layout/compose-6
        return Form::make([
            TextInput::make($customer->name)->required(),
            TextInput::make($customer->email)->email()->required(),
        ])->maxWidth(Width::FourXl);
        // #endregion forms/layout/compose-6
    })(),
    'forms/layout/compose-7' => (function () use ($product): Form {
        // #region forms/layout/compose-7
        return Form::make([
            Section::make('Details')->schema([
                TextInput::make($product->name)->required(),
            ]),
            Section::make('Inventory')->schema([
                TextInput::make($product->sku)->label('SKU')->required(),
            ]),
        ])->tableOfContents();
        // #endregion forms/layout/compose-7
    })(),
    'forms/layout/visibility' => Form::make([
        // #region forms/layout/visibility
        TextInput::make($product->name)->required(),
        Group::make()
            ->hiddenOn(Operation::Create)
            ->visibleFor('viewCost')
            ->schema([
                TextInput::make($product->cost)->nullable()->prefix('$'),
                TextInput::make($product->sale_price)->nullable()->prefix('$'),
            ]),
        // #endregion forms/layout/visibility
    ]),
    'forms/layout/lock' => Form::make([
        // #region forms/layout/lock
        Select::enum($order->status),
        Section::make('Shipping')
            ->disabledWhen(field($order->status)->isIn([OrderStatus::Shipped, OrderStatus::Delivered]))
            ->schema([
                Select::enum($order->shipping_method),
                Toggle::make($order->gift_wrap),
            ]),
        // #endregion forms/layout/lock
    ]),
    'forms/layout/lock-for-users' => Form::make([
        TextInput::make($product->name)->required(),
        // #region forms/layout/lock-for-users
        Section::make('Prices')
            ->editableFor('viewCost')
            ->schema([
                TextInput::make($product->price)->required()->prefix('$'),
                TextInput::make($product->sale_price)->nullable()->prefix('$'),
            ]),
        // #endregion forms/layout/lock-for-users
    ]),
    'forms/layout/content-4' => Form::make([
        // #region forms/layout/content-4
        Callout::make('Check the shipping address')
            ->description('Confirm the ZIP code before buying a label.')
            ->status(Status::Warning),
        // #endregion forms/layout/content-4
    ]),
    'forms/layout/content-5' => Form::make([
        // #region forms/layout/content-5
        Callout::make('Gift order')->icon(Icon::Gift)->color(Color::Success),
        // #endregion forms/layout/content-5
    ]),
    'forms/layout/content-7' => Form::make([
        // #region forms/layout/content-7
        Callout::make('Gift order')->footerActions([
            ClientAction::copy('Copy number', $order->number),
        ]),
        TextInput::make($order->number)->required(),
        // #endregion forms/layout/content-7
    ]),
    'forms/layout/content-8' => Form::make([
        // #region forms/layout/content-8
        Callout::make('Gift order')->controlActions([
            ClientAction::copy('Copy number', $order->number),
        ]),
        TextInput::make($order->number)->required(),
        // #endregion forms/layout/content-8
    ]),
    'forms/layout/content-9' => Form::make([
        // #region forms/layout/content-9
        Repeater::make($customer->addresses, Address::class, Address::fields(...)),
        EmptyState::make('No address yet')
            ->description('Add the address the customer ships to.')
            ->icon(Icon::MapPin)
            ->visibleWhen(field($customer->addresses)->blank()),
        // #endregion forms/layout/content-9
    ]),
    'forms/layout/content-10' => Form::make([
        // #region forms/layout/content-10
        Text::make('Refunds go back to the card the customer paid with.')->color(Color::Info),
        // #endregion forms/layout/content-10
    ]),
    'forms/layout/content-12' => Form::make([
        // #region forms/layout/content-12
        UnorderedList::make([
            'Check every item against the packing slip.',
            'Seal the parcel and print the label.',
        ]),
        // #endregion forms/layout/content-12
    ]),
    'forms/layout/content-11' => Form::make([
        // #region forms/layout/content-11
        IconNote::make(Icon::Lock)
            ->label('Only an admin deletes an order')
            ->color(Color::Warning),
        // #endregion forms/layout/content-11
    ]),
    'forms/layout/image' => Form::make([
        // #region forms/layout/image
        Image::make('/images/size-chart.png', 'The sizes in centimeters')->width(480),
        Image::decorative('/images/divider.svg')->width(480)->height(24),
        // #endregion forms/layout/image
    ]),
];
