<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Visibility extends WireObject
{
    /** @param  list<Operation>|Absent  $hiddenOn */
    public function __construct(
        public array|Absent $hiddenOn = Absent::Property,
        public Expr|Absent $hiddenWhen = Absent::Property,
        public Expr|Absent $visibleWhen = Absent::Property,
    ) {}
}
