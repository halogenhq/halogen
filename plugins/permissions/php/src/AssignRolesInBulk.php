<?php

declare(strict_types=1);

namespace Halogen\Permissions;

use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\Skip;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Validation\ValidationException;

/** @extends BulkAction<Model, RolesInput> */
final class AssignRolesInBulk extends BulkAction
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

    public function handle(Model $record, Input $input): void
    {
        try {
            $change = $this->assignments->assign($record, $input);
        } catch (ValidationException $refused) {
            throw new Skip($refused->getMessage());
        }
        if ($change !== null) {
            $this->changed($change);
        }
    }
}
