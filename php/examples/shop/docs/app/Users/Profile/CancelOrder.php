<?php

declare(strict_types=1);

namespace Docs\Users\Profile;

// #region users-and-access/profile/password-confirmation-1
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order, NoInput> */
final class CancelOrder extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'cancel';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::CircleX)
            ->color(Color::Danger)
            ->requiresConfirmation()
            ->modalDescription('The order will be marked as cancelled.')
            ->requiresPasswordConfirmation();
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['status' => OrderStatus::Cancelled])->save();

        return ActionResult::success("Order #{$record->number} cancelled.");
    }
}
// #endregion users-and-access/profile/password-confirmation-1
