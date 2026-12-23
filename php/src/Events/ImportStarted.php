<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\Resource;

/** A user's file passed the import's checks, and the queue has its rows. */
final readonly class ImportStarted
{
    /** @param class-string<Resource<*>> $resource */
    public function __construct(
        public string $panel,
        public string $resource,
        public int|string $actor,
        public int $rows,
    ) {}
}
