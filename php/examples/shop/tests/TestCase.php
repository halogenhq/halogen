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
        // The limit of an export's download goes on after its test.
        set_time_limit(0);
        $app = parent::createApplication();
        $app->afterResolving('migrator', function (Migrator $migrator) use ($app): void {
            $migrator->path($app->basePath('docs/database/migrations'));
            // Those that `halogen:install --ai` and `--assistant` publish.
            $migrator->path($app->basePath('../../database/ai'));
            $migrator->path($app->basePath('../../database/migrations/2026_12_24_000000_create_halogen_conversations_tables.php'));
        });

        return $app;
    }
}
