<?php

declare(strict_types=1);

namespace Halogen\Support;

use Illuminate\Contracts\Events\ShouldDispatchAfterCommit;
use Illuminate\Support\Facades\DB;

/** @internal */
final class Dispatch
{
    /** Tells the application's listeners of what has happened. One that fails is reported, since it undoes none of it. */
    public static function event(object $event): void
    {
        $dispatch = fn (): mixed => rescue(fn (): mixed => event($event));
        $event instanceof ShouldDispatchAfterCommit ? DB::afterCommit($dispatch) : $dispatch();
    }
}
