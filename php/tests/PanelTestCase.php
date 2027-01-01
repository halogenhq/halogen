<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Testing\InteractsWithPanels;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Providers\AdminPanelProvider;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Inertia\ServiceProvider;

abstract class PanelTestCase extends TestCase
{
    use InteractsWithPanels;

    /** @var array<string, string> A write goes over whatever its record holds, unless its test names a version. */
    protected $defaultHeaders = ['If-Match' => '*'];

    protected function defineEnvironment($app): void
    {
        config([
            'app.key' => 'base64:'.base64_encode(str_repeat('k', 32)),
            'auth.providers.users.model' => User::class,
        ]);
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, AppServiceProvider::class, AdminPanelProvider::class];
    }
}
