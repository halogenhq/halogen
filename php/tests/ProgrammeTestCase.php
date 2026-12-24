<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Kiosk\Flyer;
use Halogen\Tests\Fixtures\Kiosk\KioskPanelProvider;
use Halogen\Tests\Fixtures\Models\Comment;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Programme\ProgrammePanelProvider;
use Halogen\Tests\Fixtures\Programme\ProgrammePolicy;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Storage;
use Inertia\ServiceProvider;
use Laravel\Ai\AiServiceProvider;
use Laravel\Mcp\Server\McpServiceProvider;

/** A panel that guests read. */
abstract class ProgrammeTestCase extends PanelTestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        array_map(fn (string $model) => Gate::policy($model, ProgrammePolicy::class), [Post::class, Comment::class, Flyer::class]);
        Storage::fake('local');
    }

    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config([
            'app.debug' => true,
            'broadcasting.default' => 'reverb',
            'broadcasting.connections.reverb' => ['driver' => 'reverb', 'key' => 'key', 'secret' => 'secret', 'app_id' => 'programme', 'options' => ['host' => 'ws.programme.test', 'port' => '443', 'scheme' => 'https', 'useTLS' => true]],
        ]);
        Gate::define('read-newsletter', fn (?User $user): bool => true);
        Gate::define('read-handbook', fn (User $user): bool => true);
    }

    protected function migrations(): array
    {
        return [...parent::migrations(), dirname(__DIR__).'/database/ai'];
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, AiServiceProvider::class, HalogenServiceProvider::class, McpServiceProvider::class, AppServiceProvider::class, KioskPanelProvider::class, ProgrammePanelProvider::class];
    }
}
