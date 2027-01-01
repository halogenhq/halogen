<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Events\QueuedActionEnded;
use Halogen\Events\QueuedActionStarted;
use Illuminate\Queue\Events\JobAttempted;
use Illuminate\Queue\Events\JobFailed;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class OperationsServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->app->singleton(Recorder::class);
    }

    public function boot(): void
    {
        $this->loadMigrationsFrom(__DIR__.'/../database/migrations');
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
        foreach ([FailedJob::class, FinishedJob::class, Batch::class, ScheduledTask::class, Task::class] as $model) {
            Gate::policy($model, OperationsPolicy::class);
        }
        Event::listen(JobFailed::class, [Recorder::class, 'jobFailed']);
        Event::listen(JobAttempted::class, [Recorder::class, 'jobAttempted']);
        Event::listen(QueuedActionStarted::class, [Recorder::class, 'actionStarted']);
        Event::listen(QueuedActionEnded::class, [Recorder::class, 'actionEnded']);
    }
}
