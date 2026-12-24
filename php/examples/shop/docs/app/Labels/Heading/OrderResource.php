<?php

declare(strict_types=1);

namespace Docs\Labels\Heading;

// #region resources/labels-and-urls/6
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Page;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\PageHeading;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    protected string $model = Order::class;

    // The list says when the team ships.
    public function pageHeading(Page $page): ?PageHeading
    {
        return $page === Page::Index
            ? new PageHeading(subheading: 'Paid orders ship within two working days.')
            : null;
    }

    // A shipped order's edit page says it has left.
    public function recordHeading(Page $page, Model $order): ?PageHeading
    {
        return $page === Page::Edit && $order->status === OrderStatus::Shipped
            ? new PageHeading(subheading: 'This order has shipped: a change reaches the customer\'s receipt only.')
            : null;
    }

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
}
// #endregion resources/labels-and-urls/6
