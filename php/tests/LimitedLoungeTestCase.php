<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Tests\Fixtures\Lounge\LoungePanelProvider;

/** A login of the lounge lasts for an hour. */
abstract class LimitedLoungeTestCase extends LoungeTestCase
{
    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        LoungePanelProvider::$lifetime = 3600;
    }

    protected function tearDown(): void
    {
        LoungePanelProvider::$lifetime = null;
        parent::tearDown();
    }
}
