<?php

declare(strict_types=1);

namespace Docs\Tutorial\Orders;

// #region getting-started/tutorial-orders/7
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Flex;
use Halogen\Form\Form;
use Halogen\Form\Section;
use Halogen\Form\Select;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\Icon;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

/** @extends \Halogen\Resource<Order> */
class OrderResource extends Resource
{
    protected string $model = Order::class;

    public function navigationIcon(): Icon
    {
        return Icon::ShoppingCart;
    }

    public function navigationGroup(): string
    {
        return 'Sales';
    }

    public function navigationSort(): int
    {
        return 1;
    }

    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            Flex::make()->from(ContainerSize::ThreeXl)->schema([
                Section::make('Order')->columns(2)->schema([
                    TextInput::make($order->number)->prefix('#')->required()->maxLength(20)->unique(),
                    Select::relationship($order->customer->name)->label('Customer')->searchable()->required(),
                    TextInput::make($order->total)->prefix('$')->required()->minValue(0),
                    TextInput::make($order->shipping_country)->required()->maxLength(100),
                    DateTimePicker::make($order->placed_at)->required(),
                    Textarea::make($order->notes)->nullable()->rows(3)->columnSpanFull(),
                ]),
                Section::make('Status')->withoutGrow()->schema([
                    ToggleButtons::enum($order->status)
                        ->colors(OrderStatus::colors())
                        ->icons(OrderStatus::icons())
                        ->default(OrderStatus::Pending)
                        ->columns(1),
                    DateTimePicker::make($order->shipped_at),
                ]),
            ]),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->label('Order')->prefix('#')->sortable()->searchable(),
            TextColumn::relationship($order->customer->name)
                ->label('Customer')
                ->description($order->shipping_country)
                ->sortable()
                ->searchable(),
            TextColumn::make($order->status)
                ->badge()
                ->labels(OrderStatus::labels())
                ->colors(OrderStatus::colors())
                ->iconUsing(fn (Order $order): Icon => OrderStatus::icons()[$order->status->value])
                ->sortable(),
            TextColumn::count($order->items)->label('Items'),
            TextColumn::make($order->total)->money('USD')->sortable(),
            TextColumn::make($order->placed_at)->label('Placed')->dateTime()->sortable(),
        ])
            ->tabs([
                Tab::make('all'),
                Tab::make('pending')
                    ->icon(Icon::Clock)
                    ->filter($order->status, OrderStatus::Pending)
                    ->badgeCount()
                    ->badgeColor(Color::Warning),
                Tab::make('processing')
                    ->icon(Icon::Package)
                    ->filter($order->status, OrderStatus::Processing)
                    ->badgeCount()
                    ->badgeColor(Color::Info),
                Tab::make('shipped')->icon(Icon::Truck)->filter($order->status, OrderStatus::Shipped),
                Tab::make('delivered')->icon(Icon::PackageCheck)->filter($order->status, OrderStatus::Delivered),
                Tab::make('cancelled')->icon(Icon::CircleX)->filter($order->status, OrderStatus::Cancelled),
            ])
            ->searchPlaceholder('Search by order number or customer')
            ->defaultSort($order->placed_at, SortDirection::Descending);
    }
}
// #endregion getting-started/tutorial-orders/7
