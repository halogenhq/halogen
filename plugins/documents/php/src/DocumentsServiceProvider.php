<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class DocumentsServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->mergeConfigFrom(__DIR__.'/../config/halogen-documents.php', 'halogen-documents');
    }

    public function boot(): void
    {
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
        $this->publishesMigrations([__DIR__.'/../database/migrations' => $this->app->databasePath('migrations')], 'halogen-documents-migrations');
        Gate::policy(KeptDocument::class, DocumentsPolicy::class);
    }
}
