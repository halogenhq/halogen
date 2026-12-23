<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Depot\DepotPanelProvider;
use Halogen\Tests\Fixtures\Depot\OrderResource;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Illuminate\Support\Facades\Storage;
use Inertia\ServiceProvider;

/** A panel with tenants whose lists export and import. */
abstract class DepotTestCase extends PanelTestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        Storage::fake('local');
        [OrderResource::$maxRows, OrderResource::$maxBytes, OrderResource::$fails, OrderResource::$formats, OrderResource::$table] = [50_000, 1_000_000, null, null, null];
    }

    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config(['auth.providers.users.model' => Editor::class, 'inertia.testing.ensure_pages_exist' => false, 'queue.batching.database' => 'testing', 'queue.connections.database.connection' => 'testing']);
    }

    protected function defineDatabaseMigrations(): void
    {
        parent::defineDatabaseMigrations();
        $this->loadMigrationsFrom(dirname(__DIR__).'/database/migrations');
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, AppServiceProvider::class, DepotPanelProvider::class];
    }
}
