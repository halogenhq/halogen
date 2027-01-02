<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class PlannerRow extends WireObject
{
    /** @param list<UnavailableTime>|Absent $unavailable */
    public function __construct(
        public ?string $value,
        public string|Absent $label = Absent::Property,
        public array|Absent $unavailable = Absent::Property,
    ) {}
}
