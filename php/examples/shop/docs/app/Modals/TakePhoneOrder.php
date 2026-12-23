<?php

declare(strict_types=1);

namespace Docs\Modals;

// #region actions/modals/5
use App\Admin\OrderResource;
use App\Models\Customer;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Step;
use Halogen\Form\TextInput;
use Halogen\Form\Wizard;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Customer, PhoneOrderInput> */
final class TakePhoneOrder extends Action
{
    protected string $model = Customer::class;

    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Phone)
            ->schema(PhoneOrderInput::class, fn (Columns $input): array => [
                Wizard::make([
                    Step::make('Order')->schema([
                        TextInput::make($input->number)->prefix('#')->required()->maxLength(20),
                        TextInput::make($input->total)->prefix('$')->numeric()->required()->minValue(0),
                    ]),
                    Step::make('Shipping')->schema([
                        TextInput::make($input->shipping_country)->required()->maxLength(100),
                        DateTimePicker::make($input->placed_at)->required(),
                    ]),
                ]),
            ])
            ->modalSubmitActionLabel('Place order');
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $order = (new Order)->forceFill([
            'customer_id' => $record->id,
            'number' => $input->number,
            'total' => $input->total,
            'shipping_country' => $input->shipping_country,
            'placed_at' => $input->placed_at,
        ]);
        $order->save();

        return ActionResult::success('Order placed.')->redirect(OrderResource::editUrl($order));
    }
}
// #endregion actions/modals/5
