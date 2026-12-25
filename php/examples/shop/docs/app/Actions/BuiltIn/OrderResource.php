<?php

declare(strict_types=1);

namespace Docs\Actions\BuiltIn;

// #region actions/reference/built-in-actions-1
use App\Models\Order;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Width;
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
            TextInput::make($order->number)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number),
        ])->recordActions([
            ActionGroup::make([
                ViewAction::make()->inModal()->slideOver()->modalWidth(Width::Lg),
                EditAction::make(),
                DeleteAction::make(),
            ]),
        ]);
    }
}
// #endregion actions/reference/built-in-actions-1
