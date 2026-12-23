<?php

declare(strict_types=1);

namespace Docs\Pages\PackingSlip;

// #region resources/pages/view-page-4
use App\Models\Order;
use Halogen\Action\EditAction;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    protected string $model = Order::class;

    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function viewHeaderActions(Columns $order): array
    {
        return [
            // The store's site renders the slip for printing.
            UrlAction::make('Packing slip')
                ->icon(Icon::Printer)
                ->urlUsing(fn (Order $order): string => "/orders/{$order->number}/packing-slip")
                ->openUrlInNewTab(),
            EditAction::make(),
        ];
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required()->maxLength(20),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }
}
// #endregion resources/pages/view-page-4
