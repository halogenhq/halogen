<?php

declare(strict_types=1);

namespace Docs\SeveralLists\Placed;

// #region resources/listing-records/placements
use App\Enums\Role;
use App\Models\User;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\ResourceAction;
use Halogen\Notification;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Str;

/** @extends ResourceAction<Model> */
final class RequestReview extends ResourceAction
{
    protected string $model = Model::class;

    public function ability(): string
    {
        return 'viewAny';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Request review');
    }

    public function handle(Input $input): ActionResult
    {
        $records = Str::plural(class_basename($this->model()));

        Notification::make(Auth::user()?->name." asked you to review {$records}")
            ->sendToDatabase(User::query()->where('role', Role::Admin)->get());

        return ActionResult::success('Review requested.');
    }
}
// #endregion resources/listing-records/placements
