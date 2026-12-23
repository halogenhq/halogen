<?php

declare(strict_types=1);

namespace Halogen\Events;

use Halogen\Resource;
use Illuminate\Contracts\Events\ShouldDispatchAfterCommit;

/** A resource's action ran, on no record. What its modal took stays out, since it may hold a secret. */
final readonly class ResourceActionRan implements ShouldDispatchAfterCommit
{
    /**
     * @param  class-string<Resource<*>>  $resource
     */
    public function __construct(
        public string $panel,
        public string $resource,
        public string $action,
        public int|string|null $actor,
    ) {}
}
