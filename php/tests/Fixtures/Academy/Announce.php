<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\ActionResult;
use Halogen\Action\Input;
use Halogen\Action\ResourceAction;
use Illuminate\Database\Eloquent\Model;

/** @extends ResourceAction<Model> */
final class Announce extends ResourceAction
{
    protected string $model = Model::class;

    public function ability(): string
    {
        return 'create';
    }

    public function handle(Input $input): ActionResult
    {
        return ActionResult::success(class_basename($this->model()).' announced.');
    }
}
