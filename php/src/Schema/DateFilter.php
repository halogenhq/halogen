<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DateFilter extends WireObject implements BuiltinFilter
{
    protected const array TAGS = ['component' => 'DateFilter'];

    protected const array SPREADS = ['filterBase'];

    public function __construct(
        public FilterBase $filterBase,
        public DateRange|Absent $default = Absent::Property,
        public bool|Absent $time = Absent::Property,
    ) {}
}
