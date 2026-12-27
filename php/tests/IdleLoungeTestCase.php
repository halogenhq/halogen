<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Tests\Fixtures\Lounge\LoungePanelProvider;

/** The lounge logs a patron out after a quarter of an hour. */
abstract class IdleLoungeTestCase extends LoungeTestCase
{
    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        LoungePanelProvider::$idle = 900;
    }

    protected function tearDown(): void
    {
        LoungePanelProvider::$idle = null;
        parent::tearDown();
    }
}
