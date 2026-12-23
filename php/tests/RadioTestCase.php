<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Halogen\Tests\Fixtures\Radio\RadioPanelProvider;
use Inertia\ServiceProvider;

/** A panel with tenants that broadcasts, whose pages listen to a Reverb server. */
abstract class RadioTestCase extends DepotTestCase
{
    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config([
            'broadcasting.default' => 'reverb',
            'broadcasting.connections.reverb' => ['driver' => 'reverb', 'key' => 'radio-key', 'secret' => 'radio-secret', 'app_id' => 'radio', 'options' => ['host' => 'ws.radio.test', 'port' => '443', 'scheme' => 'https', 'useTLS' => true]],
        ]);
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, AppServiceProvider::class, RadioPanelProvider::class];
    }
}
