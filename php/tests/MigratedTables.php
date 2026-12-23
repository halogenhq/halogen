<?php

declare(strict_types=1);

namespace Halogen\Tests;

/** The migrations that the tables of the database come from. A test that changes the tables empties it, and the next one migrates. */
final class MigratedTables
{
    /** @var list<string> */
    public static array $paths = [];
}
