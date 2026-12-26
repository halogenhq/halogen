<?php

declare(strict_types=1);

namespace Halogen\Permissions;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Model, RolesInput> */
final class AssignRoles extends Action
{
    public function __construct(private readonly Assignments $assignments) {}

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $this->assignments->define($action);
    }

    public function handle(Model $user, RolesInput $input): ActionResult
    {
        $change = $this->assignments->assign($user, $input);
        if ($change !== null) {
            $this->changed($change);
        }

        return ActionResult::success(__('Roles saved.'));
    }
}
