<?php

declare(strict_types=1);

namespace Docs\HowItWorks;

// #region getting-started/how-it-works/writes-1
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    protected string $model = Order::class;

    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    // An order that left the warehouse stays on the books.
    #[\Override]
    public function beforeDelete(Model $order): void
    {
        if (! $order->status->isOpen()) {
            throw new ConflictHttpException("Order #{$order->number} has shipped. Cancel it instead.");
        }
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
// #endregion getting-started/how-it-works/writes-1
