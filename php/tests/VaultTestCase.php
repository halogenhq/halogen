<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Halogen\Tests\Fixtures\Vault\Keeper;
use Halogen\Tests\Fixtures\Vault\VaultPanelProvider;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Sleep;
use Inertia\ServiceProvider;
use Laravel\Mcp\Server\McpServiceProvider;

/** A panel whose users have second factors. */
abstract class VaultTestCase extends PanelTestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        Sleep::fake();
    }

    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config([
            'broadcasting.default' => 'reverb',
            'broadcasting.connections.reverb' => ['driver' => 'reverb', 'key' => 'vault-key', 'secret' => 'vault-secret', 'app_id' => 'vault', 'options' => ['host' => 'ws.vault.test', 'port' => '443', 'scheme' => 'https', 'useTLS' => true]],
        ]);
        config(['app.debug' => true, 'auth.providers.users.model' => Keeper::class, 'inertia.testing.ensure_pages_exist' => false]);
        Gate::define('open-vault', fn (Keeper $user): bool => $user->role !== 'barred');
        Gate::define('hold-the-key', fn (Keeper $user): bool => $user->role === 'admin');
    }

    protected function defineDatabaseMigrations(): void
    {
        parent::defineDatabaseMigrations();
        $this->loadMigrationsFrom(dirname(__DIR__).'/database/ai');
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, McpServiceProvider::class, AppServiceProvider::class, VaultPanelProvider::class];
    }
}
