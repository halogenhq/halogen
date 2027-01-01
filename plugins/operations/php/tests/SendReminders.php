<?php

declare(strict_types=1);

namespace Halogen\Operations\Tests;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Operations\Task;

/**
 * Puts a job on the queue, and ends before it.
 *
 * @extends Action<Task>
 */
final class SendReminders extends Action
{
    public function ability(): string
    {
        return 'send-issues';
    }

    public function definition(Definition $action): Definition
    {
        return $action->queued();
    }

    public function handle(Task $task): ActionResult
    {
        SendIssue::dispatch();

        return ActionResult::success('The reminders are on their way.');
    }
}
