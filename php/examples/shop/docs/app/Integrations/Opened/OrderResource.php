<?php

declare(strict_types=1);

namespace Docs\Integrations\Opened;

// #region integrations/resource-access/orders
use App\Admin\Actions\MarkAsShipped;
use App\Admin\Actions\MarkSelectedAsShipped;
use App\Models\Order;
use Halogen\Action\DeleteAction;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\Resource;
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

    public function form(Columns $order): Form
    {
        return Form::make([
            Textarea::make($order->notes),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number),
            TextColumn::make($order->status),
        ])
            ->recordActions([MarkAsShipped::class, DeleteAction::make()])
            ->toolbarActions([MarkSelectedAsShipped::class]);
    }

    public function ai(Columns $order): AiAccess
    {
        return AiAccess::read()
            ->description('Orders awaiting shipment or already with the carrier.')
            ->delete()
            ->action(MarkAsShipped::class)
            ->bulkAction(MarkSelectedAsShipped::class)
            ->withoutFields([$order->notes]);
    }
}
// #endregion integrations/resource-access/orders
