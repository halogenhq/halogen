<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

/** @extends Action<MissingPage> */
final class ShowPageAgain extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Stop ignoring'))->icon(Icon::Eye)->visibleUsing(fn (MissingPage $page): bool => $page->ignored_at !== null);
    }

    public function handle(MissingPage $page): ActionResult
    {
        $page->update(['ignored_at' => null]);

        return ActionResult::success(__('The page is back in the list.'));
    }
}
