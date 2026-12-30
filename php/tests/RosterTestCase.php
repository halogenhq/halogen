<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Tests\Fixtures\Festival\RosterPanelProvider;
use Laravel\Ai\AiServiceProvider;

/** A panel whose programs write lists that hold files. */
abstract class RosterTestCase extends WireTestCase
{
    protected function getPackageProviders($app): array
    {
        return [AiServiceProvider::class, ...parent::getPackageProviders($app), RosterPanelProvider::class];
    }
}
