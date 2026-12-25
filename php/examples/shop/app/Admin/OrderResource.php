<?php

declare(strict_types=1);

namespace App\Admin;

use App\Admin\Actions\MarkAsShipped;
use App\Admin\Actions\MarkSelectedAsShipped;
use App\Admin\RelationManagers\OrderItems;
use App\Enums\OrderStatus;
use App\Enums\ShippingMethod;
use App\Models\Order;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\ViewAction;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Checkbox;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Flex;
use Halogen\Form\Form;
use Halogen\Form\Radio;
use Halogen\Form\RelativeDate;
use Halogen\Form\Section;
use Halogen\Form\Select;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\TimePicker;
use Halogen\Form\ToggleButtons;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\Icon;
use Halogen\Table\Average;
use Halogen\Table\Count;
use Halogen\Table\DateFilter;
use Halogen\Table\NumberConstraint;
use Halogen\Table\QueryBuilder;
use Halogen\Table\SelectFilter;
use Halogen\Table\Sum;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextConstraint;
use Illuminate\Support\Facades\Auth;
use SortDirection;

/** @extends \Halogen\Resource<Order> */
class OrderResource extends Resource
{
    protected string $model = Order::class;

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
                    DateTimePicker::make($order->placed_at)->required()->beforeDate(RelativeDate::Now),
                    // Couriers deliver from 8 am to 8 pm, on the half hour.
                    TimePicker::make($order->deliver_after)
                        ->minTime('08:00')
                        ->maxTime('20:00')
                        ->minutesStep(30)
                        ->helperText('When the customer is home to take the parcel.'),
                    Radio::enum($order->shipping_method)->descriptions(ShippingMethod::descriptions())->default(ShippingMethod::Standard),
                    Checkbox::make($order->gift_wrap)->helperText('Ships without its prices on the packing slip.'),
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
            TextColumn::make($order->number)->label('Order')->prefix('#')->sortable()->searchable()->summarize(Count::make()),
            TextColumn::relationship($order->customer->name)
                ->label('Customer')
                ->description($order->shipping_country)
                ->sortable()
                ->searchable(),
            TextColumn::make($order->status)
                ->badge()
                ->labels(OrderStatus::labels())
                ->colors(OrderStatus::colors())
                ->sortable(),
            TextColumn::count($order->items)->label('Items'),
            TextColumn::make($order->total)->money('USD')->sortable()->summarize(Sum::make(), Average::make()),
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
            ->filters([
                DateFilter::make($order->placed_at)->label('Placed'),
                SelectFilter::enum($order->status),
                QueryBuilder::make()->constraints([
                    TextConstraint::make($order->shipping_country),
                    NumberConstraint::make($order->total),
                ]),
            ])
            // #region getting-started/tutorial-actions/3
            ->recordActions([
                MarkAsShipped::class,
                ActionGroup::make([ViewAction::make(), EditAction::make(), DeleteAction::make()]),
            ])
            // #endregion getting-started/tutorial-actions/3
            // #region getting-started/tutorial-actions/5
            ->toolbarActions([MarkSelectedAsShipped::class, DeleteBulkAction::make()])
            // #endregion getting-started/tutorial-actions/5
            ->defaultSort($order->placed_at, SortDirection::Descending);
    }

    public function infolist(Columns $order): Infolist
    {
        return Infolist::make([
            Flex::make()->from(ContainerSize::ThreeXl)->schema([
                Section::make('Order')->columns(2)->schema([
                    TextEntry::make($order->number)->prefix('#'),
                    TextEntry::relationship($order->customer->name)->label('Customer'),
                    TextEntry::make($order->total)->money('USD'),
                    TextEntry::make($order->shipping_country),
                    TextEntry::make($order->placed_at)->label('Placed')->dateTime(),
                    TextEntry::make($order->notes)->placeholder('No notes')->columnSpanFull(),
                ]),
                Section::make('Status')->withoutGrow()->schema([
                    TextEntry::make($order->status)->badge()->labels(OrderStatus::labels())->colors(OrderStatus::colors()),
                    TextEntry::make($order->shipped_at)->label('Shipped')->since()->placeholder('Not shipped'),
                ]),
            ]),
        ]);
    }

    public function relationManagers(): array
    {
        return [OrderItems::class];
    }

    // #region integrations/resource-access/orders
    public function ai(Columns $order): AiAccess
    {
        return AiAccess::read()
            ->description('Orders awaiting shipment or already with the carrier.')
            ->delete()
            ->action(MarkAsShipped::class)
            ->bulkAction(MarkSelectedAsShipped::class)
            ->withoutFields([$order->notes]);
    }
    // #endregion integrations/resource-access/orders

    // #region forms/field-basics/hidden-1
    #[\Override]
    public function mutateBeforeCreate(array $attributes): array
    {
        return [...$attributes, 'user_id' => Auth::id()];
    }
    // #endregion forms/field-basics/hidden-1
}
