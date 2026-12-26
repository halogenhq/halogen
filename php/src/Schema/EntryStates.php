<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class EntryStates extends WireObject
{
    /**
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     * @param  Map<string>  $urls
     * @param  Map<mixed>  $values
     */
    public function __construct(
        public Map $urls,
        public Map $values,
        public Map|Absent $iconNodes = Absent::Property,
    ) {}
}
