<?php

declare(strict_types=1);

namespace Docs\Modals;

// #region actions/modals/2
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Select;
use Halogen\Schema\Icon;
use Halogen\Schema\Width;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order, ChangeCustomerInput> */
final class ChangeCustomer extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::UserPen)
            ->schema(ChangeCustomerInput::class, fn (Columns $input, Columns $order): array => [
                Select::relationship($order->customer->name)->label('Customer')->searchable()->required(),
            ])
            ->fillUsing(fn (Order $order): ChangeCustomerInput => new ChangeCustomerInput($order->customer_id))
            ->modalHeadingUsing(fn (Order $order): string => "Move order #{$order->number}")
            ->modalDescriptionUsing(fn (Order $order): string => "Its total of \${$order->total} moves with it.")
            ->modalWidth(Width::Md);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['customer_id' => $input->customer_id])->save();

        return ActionResult::success('Customer changed.');
    }
}
// #endregion actions/modals/2
