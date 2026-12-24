<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\Action\ActionChange;
use Halogen\Resource;
use Illuminate\Contracts\Events\ShouldDispatchAfterCommit;
use Illuminate\Database\Eloquent\Model;

/** A bulk action ran on one of the records selected. What its modal took stays out, since it may hold a secret. */
final readonly class BulkActionRan implements ShouldDispatchAfterCommit
{
    /**
     * @param  class-string<Resource<*>>  $resource
     * @param  array<string, mixed>  $changes  The attributes that changed, without what the record's model hides.
     * @param  string  $batch  What the records of one run share.
     * @param  list<ActionChange>  $actionChanges  What the action reported with `changed()`.
     */
    public function __construct(
        public string $panel,
        public string $resource,
        public Model $record,
        public string $action,
        public int|string|null $actor,
        public array $changes,
        public string $batch,
        public array $actionChanges = [],
    ) {}
}
