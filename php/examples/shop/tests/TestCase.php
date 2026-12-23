<?php

declare(strict_types=1);

namespace Tests;

use Halogen\Testing\InteractsWithPanels;
use Illuminate\Database\Migrations\Migrator;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Foundation\Testing\TestCase as BaseTestCase;

/** Shop on its seed. */
abstract class TestCase extends BaseTestCase
{
    use InteractsWithPanels;
    use RefreshDatabase;

    protected bool $seed = true;

    public function createApplication(): Application
    {
        $app = parent::createApplication();
        $app->afterResolving('migrator', fn (Migrator $migrator) => $migrator->path($app->basePath('docs/database/migrations')));

        return $app;
    }
}
