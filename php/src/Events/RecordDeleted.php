<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\Resource;
use Illuminate\Contracts\Events\ShouldDispatchAfterCommit;
use Illuminate\Database\Eloquent\Model;

/** A panel deleted a record. */
final readonly class RecordDeleted implements ShouldDispatchAfterCommit
{
    /**
     * @param  class-string<Resource<*>>  $resource
     */
    public function __construct(
        public string $panel,
        public string $resource,
        public Model $record,
        public int|string|null $actor,
    ) {}
}
