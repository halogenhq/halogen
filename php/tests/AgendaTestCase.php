<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Tests\Fixtures\Providers\AgendaPanelProvider;

/** Beside the panel whose members each have a language and a time zone, one that has neither. */
abstract class AgendaTestCase extends PanelTestCase
{
    protected function getPackageProviders($app): array
    {
        return [...parent::getPackageProviders($app), AgendaPanelProvider::class];
    }
}
