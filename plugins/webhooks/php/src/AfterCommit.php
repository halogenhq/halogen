<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Closure;
use Halogen\Action\ActionResult;
use Halogen\Notification;
use Halogen\Schema\Status;
use Illuminate\Support\Facades\DB;

/** Queues a job once the action's transaction commits, whose writes the job reads. */
final class AfterCommit
{
    /**
     * Tells the user how it went too, which the action can't know as it returns.
     *
     * @param  Closure(): mixed  $queue
     */
    public static function tell(Closure $queue, string $queued, string $failed): ActionResult
    {
        DB::afterCommit(function () use ($queue, $queued, $failed): void {
            $isQueued = self::attempt($queue);
            Notification::make($isQueued ? $queued : $failed)->status($isQueued ? Status::Success : Status::Danger)->send();
        });

        return ActionResult::none();
    }

    /** @param Closure(): mixed $queue */
    public static function run(Closure $queue): void
    {
        DB::afterCommit(fn (): bool => self::attempt($queue));
    }

    /** @param Closure(): mixed $queue */
    private static function attempt(Closure $queue): bool
    {
        return rescue(function () use ($queue): bool {
            $queue();

            return true;
        }, false);
    }
}
