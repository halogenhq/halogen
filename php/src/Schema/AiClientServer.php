<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AiClientServer extends WireObject
{
    public function __construct(
        public AiGrantSummary $grant,
        public string $label,
        public string|Absent $issuer = Absent::Property,
    ) {}
}
