<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ProposalInput extends WireObject
{
    public function __construct(
        public string $field,
        public string $label,
        public mixed $value,
        public Component|Absent $component = Absent::Property,
    ) {}
}
