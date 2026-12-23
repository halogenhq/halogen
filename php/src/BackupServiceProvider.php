<?php

declare(strict_types=1);

namespace Halogen\Backup;

use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;
use Spatie\Backup\Events\BackupHasFailed;
use Spatie\Backup\Events\BackupWasSuccessful;
use Spatie\Backup\Events\CleanupWasSuccessful;
use Spatie\Backup\Events\HealthyBackupWasFound;
use Spatie\Backup\Events\UnhealthyBackupWasFound;

final class BackupServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
        Gate::policy(Archive::class, BackupPolicy::class);

        Event::listen(fn (BackupWasSuccessful $event) => app(Destinations::class)->succeeded($event->backupName, $event->diskName));
        Event::listen(fn (BackupHasFailed $event) => app(Destinations::class)->failed($event->backupName, $event->diskName));
        Event::listen(fn (CleanupWasSuccessful $event) => app(Destinations::class)->forget());
        Event::listen(fn (HealthyBackupWasFound $event) => app(Destinations::class)->found($event->backupName, $event->diskName, isHealthy: true));
        Event::listen(fn (UnhealthyBackupWasFound $event) => app(Destinations::class)->found($event->backupName, $event->diskName, isHealthy: false));
    }
}
