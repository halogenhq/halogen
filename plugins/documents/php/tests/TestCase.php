<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

use Halogen\Documents\DocumentsServiceProvider;
use Halogen\Documents\Testing\InteractsWithDocuments;
use Halogen\HalogenServiceProvider;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\ServiceProvider;
use Inertia\ServiceProvider as InertiaServiceProvider;
use Orchestra\Testbench\Attributes\WithMigration;
use Orchestra\Testbench\TestCase as Testbench;
use Spatie\LaravelPdf\Facades\Pdf;
use Spatie\LaravelPdf\FakePdfBuilder;
use Spatie\LaravelPdf\PdfServiceProvider;

#[WithMigration('laravel')]
abstract class TestCase extends Testbench
{
    use InteractsWithDocuments, InteractsWithPanels, RefreshDatabase;

    protected FakePdfBuilder $pdf;

    protected function setUp(): void
    {
        parent::setUp();
        Storage::fake('local');
        $this->pdf = Pdf::fake();
    }

    /**
     * @param  Application  $app
     * @return list<class-string<ServiceProvider>>
     */
    protected function getPackageProviders($app): array
    {
        return [
            InertiaServiceProvider::class,
            HalogenServiceProvider::class,
            PdfServiceProvider::class,
            DocumentsServiceProvider::class,
            AdminPanelProvider::class,
        ];
    }

    protected function defineDatabaseMigrations(): void
    {
        $this->loadMigrationsFrom(__DIR__.'/../database/migrations');
        $this->loadMigrationsFrom(__DIR__.'/migrations');
    }

    /** @param Application $app */
    protected function defineEnvironment($app): void
    {
        $config = $app->make('config');
        $config->set('auth.providers.users.model', Member::class);
        $config->set('cache.default', 'array');
        $config->set('view.paths', [__DIR__.'/views']);
    }
}
