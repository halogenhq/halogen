<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class OperationsServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
        Gate::policy(FailedJob::class, OperationsPolicy::class);
        Gate::policy(Batch::class, OperationsPolicy::class);
    }
}
