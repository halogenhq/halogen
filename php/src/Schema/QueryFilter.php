<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class QueryFilter extends WireObject implements BuiltinFilter
{
    protected const array TAGS = ['component' => 'QueryFilter'];

    protected const array SPREADS = ['filterBase'];

    /** @param  '1'|Absent  $default */
    public function __construct(
        public FilterBase $filterBase,
        public string|Absent $default = Absent::Property,
        public Form|Absent $form = Absent::Property,
        public bool|Absent $toggle = Absent::Property,
    ) {}
}
