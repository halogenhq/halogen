<?php

declare(strict_types=1);

namespace Docs\Pages\Version;

// #region actions/results/optimistic-4
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order, NoInput> */
final class RefundOrder extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label('Refund')
            ->icon(Icon::Undo2)
            ->color(Color::Danger)
            ->requiresConfirmation()
            ->requiresVersion();
    }

    public function handle(Model $record, Input $input): null
    {
        return null;
    }
}
// #endregion actions/results/optimistic-4
