<?php

declare(strict_types=1);

namespace Halogen\Signature;

use Illuminate\Support\ServiceProvider;

final class SignatureServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->app->singleton(Pictures::class);
    }

    public function boot(): void
    {
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
    }
}
