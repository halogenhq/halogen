<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Action\PageAction;
use Halogen\Schema\Icon;
use Illuminate\Support\Facades\Cache;

/**
 * Starts a new generation of the website's page cache, which each cached page is keyed by, such as after a correction.
 *
 * @extends PageAction<NoInput>
 */
final class PurgeCache extends PageAction
{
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
