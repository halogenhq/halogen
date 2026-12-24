<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\InputMode;
use Halogen\Table\CheckboxColumn;
use Halogen\Table\SelectColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;
use Halogen\Table\ToggleColumn;

$order = new Columns(Order::class);
$product = new Columns(Product::class);
$customer = new Columns(Customer::class);

return [
    'tables/editable-cells/3' => Table::make([
        // #region tables/editable-cells/3
        SelectColumn::enum($product->status)->withoutOptimistic(),
        // #endregion tables/editable-cells/3
    ]),
    'tables/editable-cells/4' => Table::make([
        // #region tables/editable-cells/4
        SelectColumn::enum($order->status)->disabledUsing(fn (Order $order): bool => $order->shipped_at !== null),
        // #endregion tables/editable-cells/4
    ]),
    'tables/editable-cells/toggle-column-1' => Table::make([
        // #region tables/editable-cells/toggle-column-1
        TextColumn::make($product->name)->searchable(),
        ToggleColumn::make($product->featured)->label('On the home page'),
        // #endregion tables/editable-cells/toggle-column-1
    ]),
    'tables/editable-cells/toggle-column-4' => Table::make([
        // #region tables/editable-cells/toggle-column-4
        ToggleColumn::make($product->featured)->onIcon(Icon::Star)->offIcon(Icon::EyeOff),
        // #endregion tables/editable-cells/toggle-column-4
    ]),
    'tables/editable-cells/toggle-column-colors' => Table::make([
        // #region tables/editable-cells/toggle-column-colors
        ToggleColumn::make($product->featured)->onColor(Color::Success)->offColor(Color::Danger),
        // #endregion tables/editable-cells/toggle-column-colors
    ]),
    'tables/editable-cells/checkbox-column-1' => Table::make([
        // #region tables/editable-cells/checkbox-column-1
        TextColumn::make($product->name)->searchable(),
        CheckboxColumn::make($product->featured),
        // #endregion tables/editable-cells/checkbox-column-1
    ]),
    'tables/editable-cells/select-column-1' => Table::make([
        // #region tables/editable-cells/select-column-1
        TextColumn::make($order->number)->searchable(),
        SelectColumn::enum($order->status)->width('10rem'),
        // #endregion tables/editable-cells/select-column-1
    ]),
    'tables/editable-cells/select-column-4' => Table::make([
        // #region tables/editable-cells/select-column-4
        SelectColumn::make($order->status)->options([
            'pending' => 'Waiting for payment',
            'processing' => 'Packing',
            'shipped' => 'On its way',
        ]),
        // #endregion tables/editable-cells/select-column-4
    ]),
    'tables/editable-cells/select-column-swatch' => Table::make([
        // #region tables/editable-cells/select-column-swatch
        SelectColumn::enum($order->status)
            ->colorUsing(fn (Order $order): Color => OrderStatus::colors()[$order->status->value]),
        // #endregion tables/editable-cells/select-column-swatch
    ]),
    'tables/editable-cells/select-column-5' => Table::make([
        // #region tables/editable-cells/select-column-5
        // An order ships through Mark as shipped, which also records when it left.
        SelectColumn::enum($order->status)->disabledOptions(OrderStatus::Shipped),
        // #endregion tables/editable-cells/select-column-5
    ]),
    'tables/editable-cells/select-column-search' => Table::make([
        // #region tables/editable-cells/select-column-search
        SelectColumn::make($customer->region)
            ->options(['California' => 'California', 'New York' => 'New York', 'Texas' => 'Texas'])
            ->nullable()
            ->searchableOptions(),
        // #endregion tables/editable-cells/select-column-search
    ]),
    'tables/editable-cells/select-column-placeholder' => Table::make([
        // #region tables/editable-cells/select-column-placeholder
        SelectColumn::make($customer->region)
            ->options(['California' => 'California', 'New York' => 'New York', 'Texas' => 'Texas'])
            ->nullable()
            ->placeholder('No state'),
        // #endregion tables/editable-cells/select-column-placeholder
    ]),
    'tables/editable-cells/select-column-required' => Table::make([
        // #region tables/editable-cells/select-column-required
        SelectColumn::make($customer->region)
            ->options(['California' => 'California', 'New York' => 'New York', 'Texas' => 'Texas'])
            ->nullable()
            ->withoutSelectablePlaceholder(),
        // #endregion tables/editable-cells/select-column-required
    ]),
    'tables/editable-cells/select-column-7' => Table::make([
        // #region tables/editable-cells/select-column-7
        SelectColumn::relationship($product->category->name)->label('Category'),
        // #endregion tables/editable-cells/select-column-7
    ]),
    'tables/editable-cells/text-input-column-1' => Table::make([
        // #region tables/editable-cells/text-input-column-1
        TextColumn::make($product->name)->searchable(),
        TextInputColumn::make($product->stock)->suffix('units')->width('8rem'),
        // #endregion tables/editable-cells/text-input-column-1
    ]),
    'tables/editable-cells/text-input-column-4' => Table::make([
        // #region tables/editable-cells/text-input-column-4
        TextInputColumn::make($customer->email)->email(),
        // #endregion tables/editable-cells/text-input-column-4
    ]),
    'tables/editable-cells/text-input-column-5' => Table::make([
        // #region tables/editable-cells/text-input-column-5
        TextInputColumn::make($customer->phone)
            ->nullable()
            ->inputMode(InputMode::Tel)
            ->placeholder('No phone'),
        // #endregion tables/editable-cells/text-input-column-5
    ]),
    'tables/editable-cells/text-input-column-6' => Table::make([
        // #region tables/editable-cells/text-input-column-6
        TextInputColumn::make($product->stock)->step(10),
        // #endregion tables/editable-cells/text-input-column-6
    ]),
    'tables/editable-cells/text-input-column-7' => Table::make([
        // #region tables/editable-cells/text-input-column-7
        TextInputColumn::make($product->price)->prefix('$')->width('9rem'),
        // #endregion tables/editable-cells/text-input-column-7
    ]),
    'tables/editable-cells/text-input-column-prefix-icon' => Table::make([
        // #region tables/editable-cells/text-input-column-prefix-icon
        TextInputColumn::make($customer->phone)
            ->nullable()
            ->prefixIcon(Icon::Phone)
            ->prefixIconColor(Color::Primary),
        // #endregion tables/editable-cells/text-input-column-prefix-icon
    ]),
    'tables/editable-cells/text-input-column-8' => Table::make([
        // #region tables/editable-cells/text-input-column-8
        TextInputColumn::make($customer->email)
            ->email()
            ->suffixIcon(Icon::Mail)
            ->suffixIconColor(Color::Gray),
        // #endregion tables/editable-cells/text-input-column-8
    ]),
];
