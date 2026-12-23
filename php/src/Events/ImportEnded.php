<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\Resource;

/** An import wrote what it could, or stopped before its last row. */
final readonly class ImportEnded
{
    /** @param class-string<Resource<*>> $resource */
    public function __construct(
        public string $panel,
        public string $resource,
        public int|string $actor,
        public int $written,
        public int $failed,
        public bool $isStopped,
    ) {}
}
