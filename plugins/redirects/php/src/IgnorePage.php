<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

/**
 * Hides a missing page that no redirect should answer, such as a scanner's, in a tab of its own.
 *
 * @extends Action<MissingPage>
 */
final class IgnorePage extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Ignore'))->icon(Icon::EyeOff)->visibleUsing(fn (MissingPage $page): bool => $page->ignored_at === null);
    }

    public function handle(MissingPage $page): ActionResult
    {
        $page->update(['ignored_at' => now()]);

        return ActionResult::success(__('The page is ignored.'));
    }
}
