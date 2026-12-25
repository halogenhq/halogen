<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Admin;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Tests\Fixtures\Models\Member;

/**
 * Gives a member the free plan and a password of the desk's.
 *
 * @extends Action<Member, NoInput>
 */
final class ResetMember extends Action
{
    public function definition(Definition $action): Definition
    {
        return $action->undoable();
    }

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Member $record): ActionResult
    {
        $record->forceFill(['plan' => 'free', 'password' => 'by-the-desk'])->save();

        return ActionResult::success('Reset.');
    }
}
