<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;

/** A panel deleted a record, and some of its files stay on their disk. It follows the commit of the delete. */
final readonly class FilesNotDeleted
{
    /**
     * @param  class-string<Resource<*>>  $resource
     * @param  non-empty-array<string, list<string>>  $files  The paths, by the field that stored them.
     */
    public function __construct(
        public string $panel,
        public string $resource,
        public Model $record,
        public int|string|null $actor,
        public array $files,
    ) {}
}
