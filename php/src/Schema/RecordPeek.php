<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RecordPeek extends WireObject
{
    /** @param  Map<list<IconElement>>|Absent  $iconNodes */
    public function __construct(
        public Infolist $infolist,
        public EntryStates $states,
        public Map|Absent $iconNodes = Absent::Property,
    ) {}
}
