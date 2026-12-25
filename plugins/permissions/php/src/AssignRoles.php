<?php

declare(strict_types=1);

namespace Halogen\Permissions;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Model, RolesInput> */
final class AssignRoles extends Action
{
    protected string $model = Model::class;

    public function __construct(private readonly Assignments $assignments) {}

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $this->assignments->define($action);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $change = $this->assignments->assign($record, $input);
        if ($change !== null) {
            $this->changed($change);
        }

        return ActionResult::success(__('Roles saved.'));
    }
}
