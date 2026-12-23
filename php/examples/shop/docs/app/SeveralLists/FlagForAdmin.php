<?php

declare(strict_types=1);

namespace Docs\SeveralLists;

// #region resources/pages/6
use App\Enums\Role;
use App\Models\User;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Notification;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;

/**
 * Asks the shop's admins to look at a record that seems wrong, from any list.
 *
 * @extends Action<Model>
 */
final class FlagForAdmin extends Action
{
    protected string $model = Model::class;

    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Flag for an admin')->icon(Icon::Flag);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        self::flag($record);

        return ActionResult::success('The admins will take a look.');
    }

    public static function flag(Model $record): void
    {
        /** @var int|string $key */
        $key = $record->getRouteKey();
        $what = class_basename($record)." {$key}";

        Notification::make(Auth::user()?->name." flagged {$what}")
            ->sendToDatabase(User::query()->where('role', Role::Admin)->get());
    }
}
// #endregion resources/pages/6
