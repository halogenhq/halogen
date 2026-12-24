<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Festival\BookingPanelProvider;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Inertia\ServiceProvider;
use Laravel\Ai\AiServiceProvider;

/** A panel whose assistant writes a form with lists, some of which hold secrets and some related records. */
abstract class BookingTestCase extends PanelTestCase
{
    protected function getPackageProviders($app): array
    {
        return [AiServiceProvider::class, ServiceProvider::class, HalogenServiceProvider::class, AppServiceProvider::class, BookingPanelProvider::class];
    }
}
