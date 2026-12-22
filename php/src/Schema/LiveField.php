<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class LiveField extends WireObject
{
    public function __construct(
        public int|Absent $debounce = Absent::Property,
        public bool|Absent $onBlur = Absent::Property,
    ) {}
}
