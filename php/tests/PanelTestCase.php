<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Providers\AdminPanelProvider;
use Inertia\ServiceProvider;
use Orchestra\Testbench\TestCase;

abstract class PanelTestCase extends TestCase
{
    protected function defineEnvironment($app): void
    {
        config(['app.key' => 'base64:'.base64_encode(str_repeat('k', 32))]);
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, AdminPanelProvider::class];
    }
}
