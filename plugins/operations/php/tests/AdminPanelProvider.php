<?php

declare(strict_types=1);

namespace Halogen\Operations\Tests;

use Halogen\Operations\Operations;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Illuminate\Support\Facades\Gate;

final class AdminPanelProvider extends PanelProvider
{
    public function register(): void
    {
        $this->booting(function (): void {
            Gate::define('open-admin', fn (Member $user): bool => true);
            Gate::define('viewOperations', fn (Member $user): bool => $user->sees);
            Gate::define('manageOperations', fn (Member $user): bool => $user->manages);
            Gate::define('send-issues', fn (Member $user): bool => $user->manages);
        });
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->localeUsing(fn (): string => app()->getLocale())
            ->databaseNotifications()
            ->plugins([
                Operations::make()->queues(['redis:mail'])->scheduleMonitor()
                    ->finishedJobs()->finishedJobsRetention(days: 3)->withoutFinishedJobs([CountView::class])
                    ->tasks([RebuildIndex::class])->queuingTasks([SendReminders::class]),
            ]);
    }
}
