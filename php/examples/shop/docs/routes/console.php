<?php

declare(strict_types=1);

// #region panels/notifications/database-12
use Illuminate\Notifications\DatabaseNotification;
use Illuminate\Support\Facades\Schedule;

Schedule::call(fn () => DatabaseNotification::query()->where('read_at', '<', now()->subDays(90))->delete())
    ->name('prune-notifications')
    ->daily();
// #endregion panels/notifications/database-12

// #region test-and-deploy/workers/6
Schedule::command('halogen:prune')->daily();
Schedule::command('queue:prune-batches')->daily();
// #endregion test-and-deploy/workers/6
