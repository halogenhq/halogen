<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Campus\CampusPanelProvider;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Inertia\ServiceProvider;

/** The academy's records in a panel that broadcasts, whose nested list and lens run in the queue. */
abstract class CampusTestCase extends RadioTestCase
{
    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, AppServiceProvider::class, CampusPanelProvider::class];
    }
}
