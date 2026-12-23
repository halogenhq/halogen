<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Tests\Fixtures\Plugins\WorkshopPanelProvider;

abstract class WorkshopTestCase extends PanelTestCase
{
    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config(['inertia.testing.ensure_pages_exist' => false]);
    }

    protected function getPackageProviders($app): array
    {
        return [...parent::getPackageProviders($app), WorkshopPanelProvider::class];
    }
}
