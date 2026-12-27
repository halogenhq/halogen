<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Tests\Fixtures\Lounge\LoungePanelProvider;

/** The panel on a guard of its own, which isn't the application's default. */
abstract class StaffLoungeTestCase extends LoungeTestCase
{
    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config(['auth.guards.staff' => ['driver' => 'session', 'provider' => 'users']]);
        LoungePanelProvider::$guard = 'staff';
    }

    protected function tearDown(): void
    {
        LoungePanelProvider::$guard = null;
        parent::tearDown();
    }
}
