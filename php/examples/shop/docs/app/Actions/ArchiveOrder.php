<?php

declare(strict_types=1);

namespace Docs\Actions;

use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order> */
final class ArchiveOrder extends Action
{
    protected string $model = Order::class;

    // #region actions/index/denial-notification
    public function ability(): string
    {
        return 'archive';
    }

    public function definition(Definition $action): Definition
    {
        return $action->authorizationNotification()
            ->authorizationMessage('Ask an admin to archive this order.');
    }
    // #endregion actions/index/denial-notification

    public function handle(Model $record, Input $input): null
    {
        return null;
    }
}
