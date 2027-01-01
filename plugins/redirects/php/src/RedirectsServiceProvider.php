<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Illuminate\Support\ServiceProvider;

final class RedirectsServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->app->singleton(Website::class);
    }

    public function boot(): void
    {
        $this->loadMigrationsFrom(__DIR__.'/../database/migrations');
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
    }
}
