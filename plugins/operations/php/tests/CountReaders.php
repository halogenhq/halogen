<?php

declare(strict_types=1);

namespace Halogen\Operations\Tests;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Operations\Task;

/**
 * Runs in the request, which no task may.
 *
 * @extends Action<Task>
 */
final class CountReaders extends Action
{
    public function ability(): string
    {
        return 'send-issues';
    }

    public function handle(Task $task): ActionResult
    {
        return ActionResult::none();
    }
}
