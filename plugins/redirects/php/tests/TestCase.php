<?php

declare(strict_types=1);

namespace Halogen\Redirects\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Redirects\AnswerOldLinks;
use Halogen\Redirects\MissingPage;
use Halogen\Redirects\MissingPageResource;
use Halogen\Redirects\Redirect;
use Halogen\Redirects\RedirectResource;
use Halogen\Redirects\RedirectsServiceProvider;
use Halogen\Testing\InteractsWithPanels;
use Halogen\Testing\ResourceTester;
use Illuminate\Contracts\Http\Kernel as HttpKernel;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Http\Kernel;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\ServiceProvider;
use Inertia\ServiceProvider as InertiaServiceProvider;
use Orchestra\Testbench\TestCase as Testbench;

abstract class TestCase extends Testbench
{
    use InteractsWithPanels, RefreshDatabase;

    /**
     * @param  Application  $app
     * @return list<class-string<ServiceProvider>>
     */
    protected function getPackageProviders($app): array
    {
        return [
            InertiaServiceProvider::class,
            HalogenServiceProvider::class,
            RedirectsServiceProvider::class,
            AdminPanelProvider::class,
        ];
    }

    protected function defineDatabaseMigrations(): void
    {
        $this->loadMigrationsFrom(__DIR__.'/migrations');
    }

    /** @param Application $app */
    protected function defineEnvironment($app): void
    {
        $config = $app->make('config');
        $config->set('auth.providers.users.model', Member::class);
        $config->set('cache.default', 'array');
    }

    /** As an application does in `bootstrap/app.php`. */
    protected function appendMiddleware(): void
    {
        $kernel = app(HttpKernel::class);
        $this->assertInstanceOf(Kernel::class, $kernel);
        $kernel->pushMiddleware(AnswerOldLinks::class);
    }

    protected function redirects(): ResourceTester
    {
        return $this->panel()->resource(RedirectResource::class);
    }

    protected function missing(): ResourceTester
    {
        return $this->panel()->resource(MissingPageResource::class);
    }

    protected function redirect(string $from, string $to): Redirect
    {
        return Redirect::query()->create(['from_path' => $from, 'to_path' => $to]);
    }

    protected function missingPage(string $path): MissingPage
    {
        return MissingPage::query()->create(['path' => $path, 'hits' => 1, 'first_seen_at' => now(), 'last_seen_at' => now()]);
    }

    /** @param array<string, string> $redirects Where each old address leads, the oldest first. */
    protected function assertRedirects(array $redirects): void
    {
        $this->assertSame($redirects, Redirect::query()->orderBy('id')->pluck('to_path', 'from_path')->all());
    }

    protected function assertMissingPages(string ...$paths): void
    {
        $this->assertEqualsCanonicalizing($paths, MissingPage::query()->pluck('path')->all());
    }
}
