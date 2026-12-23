<?php

declare(strict_types=1);

namespace Tests;

use Docs\Testing\TestCase as BaseTestCase;
use Illuminate\Database\Migrations\Migrator;
use Illuminate\Foundation\Application;

/** Shop on its seed. */
abstract class TestCase extends BaseTestCase
{
    public function createApplication(): Application
    {
        $app = parent::createApplication();
        $app->afterResolving('migrator', fn (Migrator $migrator) => $migrator->path($app->basePath('docs/database/migrations')));

        return $app;
    }
}
