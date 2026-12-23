<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\PageAction;
use Halogen\Schema\Icon;
use Illuminate\Support\Facades\Cache;

/** Gives readers fresh pages, such as after a correction. */
final class PurgeCache extends PageAction
{
    /** The website keys each cached page by its number, so the next one makes every page render afresh. */
    public const string GENERATION = 'website:pages:generation';

    public function ability(): string
    {
        return 'update-settings';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__("Purge the website's cache"))
            ->pastLabel(__("Purged the website's cache"))
            ->icon(Icon::RefreshCw)
            ->requiresConfirmation()
            ->modalDescription(__('Every page renders afresh on its next visit, which slows the website for a while.'))
            ->authorizationTooltip();
    }

    public function handle(Input $input): ActionResult
    {
        Cache::add(self::GENERATION, 0, now()->addYear());
        Cache::increment(self::GENERATION);

        return ActionResult::success(__("The website's cache was purged."));
    }
}
