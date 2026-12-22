<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\Resource;
use Illuminate\Contracts\Events\ShouldDispatchAfterCommit;
use Illuminate\Database\Eloquent\Model;

/** A panel created a record. */
final readonly class RecordCreated implements ShouldDispatchAfterCommit
{
    /**
     * @param  class-string<Resource<*>>  $resource
     * @param  array<string, mixed>  $changes  What the record holds, without what its model hides.
     */
    public function __construct(
        public string $panel,
        public string $resource,
        public Model $record,
        public int|string|null $actor,
        public array $changes,
    ) {}
}
