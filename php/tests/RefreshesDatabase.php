<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Illuminate\Foundation\Testing\DatabaseTruncation;
use Illuminate\Foundation\Testing\RefreshDatabaseState;
use Illuminate\Support\Facades\DB;

use function Orchestra\Testbench\load_migration_paths;

/**
 * An empty database for each test, whose keys count from 1 on every engine: a server's sequences go on after a rollback,
 * so its tables are truncated.
 */
trait RefreshesDatabase
{
    use DatabaseTruncation;

    /** @return list<string> */
    abstract protected function migrations(): array;

    protected function defineDatabaseMigrations(): void
    {
        // The limit of an export's download goes on after its test.
        set_time_limit(0);
        assert($this->app !== null);
        load_migration_paths($this->app, $this->migrations());
        $this->beforeApplicationDestroyed(fn () => DB::disconnect());
    }

    protected function beforeTruncatingDatabase(): void
    {
        if ($this->usesSqliteInMemoryDatabaseConnection() || MigratedTables::$paths !== $this->migrations()) {
            RefreshDatabaseState::$migrated = false;
            static::$allTables = [];
        }
        MigratedTables::$paths = $this->migrations();
    }
}
