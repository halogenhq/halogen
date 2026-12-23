<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\Resource;

/** A user got the file of an export, one that streamed or one that the queue wrote. */
final readonly class ExportDownloaded
{
    /** @param class-string<Resource<*>> $resource */
    public function __construct(
        public string $panel,
        public string $resource,
        public int|string|null $actor,
        public string $file,
    ) {}
}
