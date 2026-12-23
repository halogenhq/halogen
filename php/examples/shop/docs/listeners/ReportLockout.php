<?php

declare(strict_types=1);

namespace App\Listeners;

// #region test-and-deploy/doctor/observability-3
use Illuminate\Auth\Events\Lockout;
use Illuminate\Support\Facades\Log;

final class ReportLockout
{
    public function handle(Lockout $event): void
    {
        Log::warning('Review login activity.', ['path' => $event->request->path(), 'ip' => $event->request->ip()]);
    }
}
// #endregion test-and-deploy/doctor/observability-3
