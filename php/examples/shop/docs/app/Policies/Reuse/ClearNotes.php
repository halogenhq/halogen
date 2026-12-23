<?php

declare(strict_types=1);

namespace Docs\Policies\Reuse;

// #region users-and-access/policies/reuse
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Input;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order> */
final class ClearNotes extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['notes' => null])->save();

        return ActionResult::success('The notes are gone.');
    }
}
// #endregion users-and-access/policies/reuse
