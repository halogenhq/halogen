<?php

declare(strict_types=1);

namespace Docs\CustomPages\Header;

// #region panels/pages/6
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\PageAction;
use Halogen\Schema\Icon;
use Illuminate\Support\Facades\Cache;

final class ClearCache extends PageAction
{
    public function ability(): string
    {
        return 'clear-cache';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Clear the cache')->icon(Icon::RefreshCw)->requiresConfirmation();
    }

    public function handle(Input $input): ActionResult
    {
        Cache::flush();

        return ActionResult::success('The cache was cleared.');
    }
}
// #endregion panels/pages/6
