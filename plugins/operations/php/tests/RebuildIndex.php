<?php

declare(strict_types=1);

namespace Halogen\Operations\Tests;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Operations\Task;
use RuntimeException;

/** @extends Action<Task> */
final class RebuildIndex extends Action
{
    public static bool $isAnswering = true;

    public function ability(): string
    {
        return 'send-issues';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Rebuild the index')->modalDescription('Every product is indexed again.')->queue('search');
    }

    public function handle(Task $task): ActionResult
    {
        self::$isAnswering || throw new RuntimeException('The index is gone.');

        return ActionResult::success('The index is rebuilt.');
    }
}
