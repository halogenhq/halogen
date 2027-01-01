<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class EmailTextsServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
        $this->loadMigrationsFrom(__DIR__.'/../database/migrations');
        $this->loadViewsFrom(__DIR__.'/../views', 'halogen-email-texts');
        Gate::policy(LanguageText::class, EmailTextsPolicy::class);
    }
}
