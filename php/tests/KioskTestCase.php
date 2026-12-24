<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Testing\ResourceTester;
use Halogen\Tests\Fixtures\Kiosk\Flyer;
use Halogen\Tests\Fixtures\Kiosk\FlyerPolicy;
use Halogen\Tests\Fixtures\Kiosk\FlyerResource;
use Halogen\Tests\Fixtures\Kiosk\FlyerStore;
use Halogen\Tests\Fixtures\Kiosk\KioskPanelProvider;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Storage;
use Laravel\Ai\AiServiceProvider;
use Laravel\Mcp\Server\McpServiceProvider;

/** A panel whose records another service keeps. */
abstract class KioskTestCase extends PanelTestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        Gate::policy(Flyer::class, FlyerPolicy::class);
        Storage::fake('local');
        [FlyerStore::$flyers, FlyerStore::$calls, FlyerStore::$isDown] = [[], [], false];
        [FlyerResource::$hook, FlyerResource::$pages] = [null, ['create' => true, 'edit' => true, 'view' => true]];
    }

    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config(['app.debug' => true]);
    }

    protected function migrations(): array
    {
        return [...parent::migrations(), dirname(__DIR__).'/database/ai'];
    }

    protected function getPackageProviders($app): array
    {
        return [...parent::getPackageProviders($app), AiServiceProvider::class, McpServiceProvider::class, KioskPanelProvider::class];
    }

    /** The flyers, as a user of the role sees them. */
    public function flyers(string $role = 'admin'): ResourceTester
    {
        $this->actingAs(user($role));

        return $this->panel('kiosk')->resource(FlyerResource::class);
    }
}
