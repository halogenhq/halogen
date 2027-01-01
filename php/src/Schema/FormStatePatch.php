<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FormStatePatch extends WireObject
{
    /**
     * @param  Map<FieldPatch>|Absent  $fields
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     * @param  Map<list<int|null>>|Absent  $items
     * @param  Map<mixed>|Absent  $state
     */
    public function __construct(
        public Map|Absent $fields = Absent::Property,
        public Map|Absent $iconNodes = Absent::Property,
        public Map|Absent $items = Absent::Property,
        public Map|Absent $state = Absent::Property,
    ) {}
}
