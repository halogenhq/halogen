<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Dashboards;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\PageAction;
use Halogen\Tests\Fixtures\Models\Post;

final class ClearReports extends PageAction
{
    public function ability(): string
    {
        return 'feature';
    }

    public function abilityModel(): string
    {
        return Post::class;
    }

    public function definition(Definition $action): Definition
    {
        return $action->requiresConfirmation();
    }

    public function handle(Input $input): ActionResult
    {
        return ActionResult::success('Cleared.');
    }
}
