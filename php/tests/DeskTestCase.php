<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Tests\Fixtures\Desk\DeskPanelProvider;

/** A panel whose posts have actions of the host's own. */
abstract class DeskTestCase extends PanelTestCase
{
    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config(['app.debug' => true]);
    }

    protected function getPackageProviders($app): array
    {
        return [...parent::getPackageProviders($app), DeskPanelProvider::class];
    }
}
