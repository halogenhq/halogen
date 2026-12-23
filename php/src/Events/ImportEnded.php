<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\Resource;

/** An import wrote what it could, or stopped before its last row. */
final readonly class ImportEnded
{
    /**
     * @param  class-string<Resource<*>>  $resource
     * @param  int|string|null  $tenant  The key of the one that the import ran under.
     */
    public function __construct(
        public string $panel,
        public string $resource,
        public int|string $actor,
        public int $written,
        public int $failed,
        public ImportEnd $end,
        public int|string|null $tenant = null,
    ) {}
}
