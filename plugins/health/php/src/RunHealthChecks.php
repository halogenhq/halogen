<?php

declare(strict_types=1);

namespace Halogen\Health;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\PageAction;
use Halogen\Notification;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Contracts\Cache\Repository;
use Illuminate\Contracts\Console\Kernel;
use Spatie\Health\Commands\PauseHealthChecksCommand;
use Spatie\Health\Commands\RunHealthChecksCommand;
use Throwable;

/** Runs every check and keeps its results, as `health:check` does. */
final class RunHealthChecks extends PageAction
{
    public function __construct(private readonly Kernel $artisan, private readonly Repository $cache) {}

    public function ability(): string
    {
        return 'runHealthChecks';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Run checks'))->icon(Icon::RefreshCw)->rateLimit(Limit::perMinute(5));
    }

    public function handle(Input $input): ActionResult
    {
        return ActionResult::notify($this->run());
    }

    private function run(): Notification
    {
        // The command answers a pause as it answers a run.
        if ($this->cache->get(PauseHealthChecksCommand::CACHE_KEY)) {
            return Notification::make(__('The checks are paused.'))
                ->body(__('They run again when the pause ends, or after health:resume.'))
                ->status(Status::Warning);
        }
        try {
            $this->artisan->call(RunHealthChecksCommand::class);
        } catch (Throwable $error) {
            report($error);

            return Notification::make(__("The checks didn't finish."))->body(__('The log has the error.'))->status(Status::Danger);
        }
        $count = LatestRun::get()->problems()->count();

        return $count === 0
            ? Notification::make(__('All checks pass.'))->status(Status::Success)
            : Notification::make(trans_choice(':count check needs attention.|:count checks need attention.', $count))->status(Status::Warning);
    }
}
