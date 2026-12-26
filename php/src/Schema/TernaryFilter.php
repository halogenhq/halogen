<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TernaryFilter extends WireObject implements BuiltinFilter
{
    protected const array TAGS = ['component' => 'TernaryFilter'];

    protected const array SPREADS = ['filterBase'];

    /** @param  '0'|'1'|Absent  $default */
    public function __construct(
        public FilterBase $filterBase,
        public string|Absent $default = Absent::Property,
        public string|Absent $falseLabel = Absent::Property,
        public string|Absent $placeholder = Absent::Property,
        public string|Absent $trueLabel = Absent::Property,
    ) {}
}
