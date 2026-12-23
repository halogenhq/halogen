<?php

declare(strict_types=1);

namespace Docs\Actions\Headers;

use App\Admin\Actions\MarkAsShipped;
use App\Models\Order;
use Docs\Actions\CancelStaleOrders;
use Halogen\Action\DeleteAction;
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

    public function form(Columns $order): Form
    {
        return Form::make([TextInput::make($order->number)->required()]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([TextColumn::make($order->number)]);
    }

    // #region actions/index/resource-headers
    public function indexHeaderActions(): array
    {
        return [CancelStaleOrders::class];
    }

    public function createHeaderActions(): array
    {
        return [UrlAction::make('Shipping rates')->icon(Icon::Truck)->url('https://carrier.example/rates')];
    }

    public function editHeaderActions(Columns $order): array
    {
        return [MarkAsShipped::class, DeleteAction::make()];
    }

    public function viewHeaderActions(Columns $order): array
    {
        return [MarkAsShipped::class, EditAction::make()];
    }
    // #endregion actions/index/resource-headers
}
