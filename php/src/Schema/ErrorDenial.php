<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ErrorDenial extends WireObject
{
    public function __construct(
        public string|Absent $label = Absent::Property,
        public string|Absent $policyMethod = Absent::Property,
    ) {}
}
