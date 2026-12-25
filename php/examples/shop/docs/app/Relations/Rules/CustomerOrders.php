<?php

declare(strict_types=1);

namespace Docs\Relations\Rules;

use App\Models\Customer;
use App\Models\Order;
use Closure;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Support\Facades\Auth;

/** @extends RelationManager<Customer, Order> */
final class CustomerOrders extends RelationManager
{
    public function relationship(Columns $customer): Relation
    {
        return $customer->orders;
    }

    // #region resources/managing-relationships/rules
    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required()->maxLength(20)->notOneOf('TEST'),
            TextInput::make($order->total)->prefix('$')->required()->rules([
                function (string $attribute, mixed $value, Closure $fail): void {
                    if ($value > 1000 && Auth::user()?->isAdmin() !== true) {
                        $fail('Only an admin may add an order over $1,000.');
                    }
                },
            ]),
        ]);
    }
    // #endregion resources/managing-relationships/rules

    public function table(Columns $order): Table
    {
        return Table::make([TextColumn::make($order->number)]);
    }
}
