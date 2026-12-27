<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\ResourceAction;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends ResourceAction<Post> */
final class PrintIndex extends ResourceAction
{
    public function ability(): string
    {
        return 'create';
    }

    public function definition(Definition $action): Definition
    {
        return $action->downloads();
    }

    public function handle(): ActionResult
    {
        return Post::query()->doesntExist()
            ? ActionResult::danger('The desk is empty.')
            : ActionResult::download(response()->streamDownload(fn () => print Post::query()->get()->implode('title', ','), 'index.txt'));
    }
}
