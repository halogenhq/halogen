<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Tests\Fixtures\Catalog\CatalogPanelProvider;

abstract class CatalogTestCase extends AcademyTestCase
{
    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        $app->usePublicPath(__DIR__.'/Fixtures/Studio/public');
        config(['inertia.testing.ensure_pages_exist' => false]);
    }

    protected function getPackageProviders($app): array
    {
        return [...parent::getPackageProviders($app), CatalogPanelProvider::class];
    }
}
