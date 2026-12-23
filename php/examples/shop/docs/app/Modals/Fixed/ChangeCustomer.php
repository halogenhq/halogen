<?php

declare(strict_types=1);

namespace Docs\Modals\Fixed;

use App\Models\Order;
use Docs\Modals\ChangeCustomerInput;
use Halogen\Action\Action;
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

    // #region actions/modals/3
    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::UserPen)
            ->schema(ChangeCustomerInput::class, fn (Columns $input): array => [
                Select::make($input->customer_id)
                    ->label('Customer')
                    ->options([2 => 'Ethan Carter', 3 => 'Poppy Turner', 9 => 'Hugo Fontaine'])
                    ->required(),
            ])
            ->modalHeading('Move order')
            ->modalDescription('The order, its items and its total go to this customer.')
            ->modalWidth(Width::Md);
    }
    // #endregion actions/modals/3

    public function handle(Model $record, Input $input): null
    {
        $record->forceFill(['customer_id' => $input->customer_id])->save();

        return null;
    }
}
