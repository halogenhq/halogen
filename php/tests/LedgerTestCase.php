<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Tests\Fixtures\Ledger\LedgerPanelProvider;

/** A panel that logs its writes. */
abstract class LedgerTestCase extends PanelTestCase
{
    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config(['app.debug' => true]);
    }

    protected function getPackageProviders($app): array
    {
        return [...parent::getPackageProviders($app), LedgerPanelProvider::class];
    }
}
