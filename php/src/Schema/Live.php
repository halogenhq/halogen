<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class Live extends WireObject
{
    public function __construct(public bool|Absent $auto = Absent::Property) {}
}
