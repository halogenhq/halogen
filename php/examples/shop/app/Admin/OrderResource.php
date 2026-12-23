<?php

declare(strict_types=1);

namespace App\Admin;

use App\Enums\OrderStatus;
use App\Enums\ShippingMethod;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Checkbox;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Radio;
use Halogen\Form\RelativeDate;
use Halogen\Form\Select;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\TimePicker;
use Halogen\Form\ToggleButtons;
use Halogen\Resource;
use Halogen\Table\Average;
use Halogen\Table\Count;
use Halogen\Table\NumberConstraint;
use Halogen\Table\QueryBuilder;
use Halogen\Table\SelectFilter;
use Halogen\Table\Sum;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextConstraint;
use Illuminate\Support\Facades\Auth;
use SortDirection;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    protected string $model = Order::class;

    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->prefix('#')->required()->maxLength(20)->unique(),
            Select::relationship($order->customer->name)->label('Customer')->searchable()->required(),
            TextInput::make($order->total)->prefix('$')->required()->minValue(0),
            TextInput::make($order->shipping_country)->required()->maxLength(100),
            DateTimePicker::make($order->placed_at)->required()->beforeDate(RelativeDate::Now),
            TimePicker::make($order->deliver_after)
                ->minTime('08:00')
                ->maxTime('20:00')
                ->minutesStep(30)
                ->helperText('When the customer is home to take the parcel.'),
            Radio::enum($order->shipping_method)->descriptions(ShippingMethod::descriptions())->default(ShippingMethod::Standard),
            Checkbox::make($order->gift_wrap)->helperText('Ships without its prices on the packing slip.'),
            Textarea::make($order->notes)->nullable()->rows(3)->columnSpanFull(),
            ToggleButtons::enum($order->status)->colors(OrderStatus::colors())->icons(OrderStatus::icons())->default(OrderStatus::Pending),
            DateTimePicker::make($order->shipped_at),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->label('Order')->prefix('#')->sortable()->searchable()->summarize(Count::make()),
            TextColumn::relationship($order->customer->name)->label('Customer')->sortable()->searchable(),
            TextColumn::make($order->status)->badge()->labels(OrderStatus::labels())->colors(OrderStatus::colors())->sortable(),
            TextColumn::make($order->total)->money('USD')->sortable()->summarize(Sum::make(), Average::make()),
            TextColumn::make($order->placed_at)->label('Placed')->dateTime()->sortable(),
        ])->filters([
            SelectFilter::enum($order->status),
            QueryBuilder::make()->constraints([
                TextConstraint::make($order->shipping_country),
                NumberConstraint::make($order->total),
            ]),
        ])->defaultSort($order->placed_at, SortDirection::Descending);
    }

    // #region forms/field-basics/hidden-1
    public function mutateBeforeCreate(array $attributes): array
    {
        return [...$attributes, 'user_id' => Auth::id()];
    }
    // #endregion forms/field-basics/hidden-1
}
