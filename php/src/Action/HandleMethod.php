<?php

declare(strict_types=1);

namespace Halogen\Action;

use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Support\HostMethod;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Str;

/** @internal */
final readonly class HandleMethod
{
    /**
     * What keeps a run from calling an action's `handle()`, for the boot check.
     *
     * @param  Action<*, *>|BulkAction<*, *>|BulkCollectionAction<*, *>|ResourceAction<*, *>|FormAction<*, *>  $action
     * @param  class-string<Input>|null  $input
     */
    public static function problem(Action|BulkAction|BulkCollectionAction|ResourceAction|FormAction $action, ?string $input): ?string
    {
        $input ??= NoInput::class;
        $given = match (true) {
            $action instanceof FormAction => ['state' => FormState::class, 'columns' => Columns::class, 'input' => $input],
            $action instanceof ResourceAction => ['input' => $input],
            $action instanceof BulkCollectionAction => ['records' => Collection::class, 'input' => $input],
            default => [Str::camel(class_basename($action->model())) => $action->model(), 'input' => $input],
        };

        return (new HostMethod('handle', 'a run', $given, $action instanceof BulkAction ? null : ActionResult::class))->problem($action);
    }
}
