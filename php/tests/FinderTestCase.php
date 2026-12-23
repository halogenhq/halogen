<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Tests\Fixtures\Finder\FinderPanelProvider;

/** A panel whose records the command palette finds. */
abstract class FinderTestCase extends PanelTestCase
{
    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config(['app.debug' => true]);
    }

    protected function getPackageProviders($app): array
    {
        return [...parent::getPackageProviders($app), FinderPanelProvider::class];
    }
}
