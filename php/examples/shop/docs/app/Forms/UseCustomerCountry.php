<?php

declare(strict_types=1);

namespace Docs\Forms;

// #region forms/field-basics/form-actions-1
use App\Models\Customer;
use App\Models\Order;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Schema\Icon;

/** @extends FormAction<Order> */
final class UseCustomerCountry extends FormAction
{
    protected string $model = Order::class;

    public function definition(Definition $action): Definition
    {
        return $action
            ->label("Use the customer's country")
            ->icon(Icon::MapPin)
            ->iconButton();
    }

    public function handle(FormState $state, Columns $order): ?ActionResult
    {
        $customer = Customer::query()->find($state->get($order->customer_id));
        abort_if($customer === null, 422, 'Choose the customer first.');

        $state->set($order->shipping_country, $customer->country);

        return null;
    }
}
// #endregion forms/field-basics/form-actions-1
