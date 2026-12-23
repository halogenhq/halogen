<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Gazette\GazettePanelProvider;
use Halogen\Tests\Fixtures\Gazette\Photos;
use Halogen\Tests\Fixtures\Gazette\Stickers;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Illuminate\Support\Facades\Storage;
use Inertia\ServiceProvider;
use Laravel\Mcp\Server\McpServiceProvider;

/** A panel with tenants whose articles hold values in a table of their own. */
abstract class GazetteTestCase extends PanelTestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        Storage::fake('local');
        Storage::fake('public');
        [Stickers::$problems, Stickers::$loads, Photos::$fails] = [[], 0, false];
    }

    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config(['auth.providers.users.model' => Editor::class, 'inertia.testing.ensure_pages_exist' => false, 'queue.batching.database' => config('database.default')]);
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, McpServiceProvider::class, AppServiceProvider::class, GazettePanelProvider::class];
    }

    protected function migrations(): array
    {
        return [...parent::migrations(), dirname(__DIR__).'/database/ai'];
    }
}
