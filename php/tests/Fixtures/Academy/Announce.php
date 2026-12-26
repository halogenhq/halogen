<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\ActionResult;
use Halogen\Action\ResourceAction;
use Illuminate\Database\Eloquent\Model;

/** @extends ResourceAction<Model> */
final class Announce extends ResourceAction
{
    public function ability(): string
    {
        return 'create';
    }

    public function handle(): ActionResult
    {
        return ActionResult::success(class_basename($this->model()).' announced.');
    }
}
