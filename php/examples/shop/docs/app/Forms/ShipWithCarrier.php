<?php

declare(strict_types=1);

namespace Docs\Forms;

// #region forms/expressions/live-fields-4
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order, ShipInput> */
final class ShipWithCarrier extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'ship';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(ShipInput::class, fn (Columns $input): array => [
            Select::make($input->carrier)
                ->options(['ups' => 'UPS', 'fedex' => 'FedEx', 'dhl' => 'DHL'])
                ->required()
                ->afterStateUpdated(function (FormState $state) use ($input): void {
                    // UPS numbers start with "1Z", which the team then completes from the label.
                    if ($state->get($input->carrier) === 'ups') {
                        $state->set($input->tracking_number, '1Z');
                    }
                }),
            TextInput::make($input->tracking_number)->required()->maxLength(40),
        ]);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();

        return ActionResult::success("Order #{$record->number} shipped.");
    }
}
// #endregion forms/expressions/live-fields-4
