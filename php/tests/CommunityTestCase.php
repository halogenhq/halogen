<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Tests\Fixtures\Providers\CommunityPanelProvider;

/** An application west of UTC, where a day that anything shifts shows. */
abstract class CommunityTestCase extends PanelTestCase
{
    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config(['app.timezone' => 'America/New_York']);
        date_default_timezone_set('America/New_York');
    }

    protected function getPackageProviders($app): array
    {
        return [...parent::getPackageProviders($app), CommunityPanelProvider::class];
    }
}
