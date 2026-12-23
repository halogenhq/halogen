<?php

declare(strict_types=1);

namespace Docs\Modals\Heading;

use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order> */
final class CancelOrder extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'update';
    }

    // #region actions/modals/confirmation-3
    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::CircleX)
            ->color(Color::Danger)
            ->requiresConfirmation()
            ->modalHeading('Cancel this order?')
            ->modalDescription('The customer gets no parcel; the order leaves the open tabs.')
            ->modalSubmitActionLabel('Cancel the order');
    }
    // #endregion actions/modals/confirmation-3

    public function handle(Model $record, Input $input): null
    {
        $record->forceFill(['status' => OrderStatus::Cancelled])->save();

        return null;
    }
}
