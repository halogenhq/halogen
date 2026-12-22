<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\Resource;
use Illuminate\Contracts\Events\ShouldDispatchAfterCommit;
use Illuminate\Database\Eloquent\Model;

/** A panel saved a change of a record. */
final readonly class RecordUpdated implements ShouldDispatchAfterCommit
{
    /**
     * @param  class-string<Resource<*>>  $resource
     * @param  array<string, mixed>  $changes  The attributes that changed, without what the record's model hides.
     */
    public function __construct(
        public string $panel,
        public string $resource,
        public Model $record,
        public int|string|null $actor,
        public array $changes,
    ) {}
}
