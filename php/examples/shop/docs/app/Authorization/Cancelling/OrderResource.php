<?php

declare(strict_types=1);

namespace Docs\Authorization\Cancelling;

use App\Enums\OrderStatus;
use App\Models\Order;
use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Support\Facades\Auth;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    protected string $model = Order::class;

    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    // #region users-and-access/authorization/2
    public function form(Columns $order): Form
    {
        return Form::make([
            Select::enum($order->status)
                ->required()
                ->rules([function (string $attribute, mixed $value, Closure $fail): void {
                    if ($value === OrderStatus::Cancelled->value && ! Auth::user()?->isAdmin()) {
                        $fail('The selected status is invalid.');
                    }
                }]),
        ]);
    }
    // #endregion users-and-access/authorization/2

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }
}
