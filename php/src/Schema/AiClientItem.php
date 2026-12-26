<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AiClientItem extends WireObject
{
    /** @param  list<AiClientServer>  $servers */
    public function __construct(
        public string $connectedAt,
        public string $id,
        public string $name,
        public array $servers,
        public string|Absent $host = Absent::Property,
        public string|Absent $lastUsedAt = Absent::Property,
        public string|Absent $logoUrl = Absent::Property,
    ) {}
}
