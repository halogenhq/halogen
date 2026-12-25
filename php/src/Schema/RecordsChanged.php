<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RecordsChanged extends WireObject
{
    /** @param  list<int|string>  $keys */
    public function __construct(
        public string $panel,
        public ?string $tenant,
        public string $resource,
        public array $keys,
        public int|string $actor,
        public bool $deleted,
    ) {}
}
