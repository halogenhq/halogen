<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Live extends WireObject
{
    public function __construct(public bool|Absent $auto = Absent::Property) {}
}
