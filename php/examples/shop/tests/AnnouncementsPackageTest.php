<?php

declare(strict_types=1);

namespace Tests;

use Acme\Announcements\Tests\AnnouncementsTest;
use Illuminate\Foundation\Testing\RefreshDatabaseState;

/** The tests of the docs' package, on a database of its own beside Shop's. */
final class AnnouncementsPackageTest extends AnnouncementsTest
{
    public static function setUpBeforeClass(): void
    {
        parent::setUpBeforeClass();
        self::forgetDatabase();
    }

    public static function tearDownAfterClass(): void
    {
        self::forgetDatabase();
        parent::tearDownAfterClass();
    }

    private static function forgetDatabase(): void
    {
        RefreshDatabaseState::$migrated = false;
        RefreshDatabaseState::$inMemoryConnections = [];
    }
}
