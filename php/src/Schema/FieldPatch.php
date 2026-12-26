<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FieldPatch extends WireObject
{
    /** @param  list<SelectOption>|Absent  $options */
    public function __construct(
        public bool|Absent $disabled = Absent::Property,
        public bool|Absent $hidden = Absent::Property,
        public array|Absent $options = Absent::Property,
        public bool|Absent $required = Absent::Property,
    ) {}
}
