<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SelectFilter extends WireObject implements BuiltinFilter
{
    protected const array TAGS = ['component' => 'SelectFilter'];

    protected const array SPREADS = ['filterBase'];

    /**
     * @param  list<string>|string|Absent  $default
     * @param  Map<string>|Absent  $options
     */
    public function __construct(
        public FilterBase $filterBase,
        public array|string|Absent $default = Absent::Property,
        public bool|Absent $emptyOption = Absent::Property,
        public string|Absent $emptyOptionLabel = Absent::Property,
        public bool|Absent $multiple = Absent::Property,
        public Map|Absent $options = Absent::Property,
        public string|Absent $placeholder = Absent::Property,
        public bool|Absent $preload = Absent::Property,
        public FilterRelationship|Absent $relationship = Absent::Property,
        public bool|Absent $searchResults = Absent::Property,
        public bool|Absent $searchable = Absent::Property,
    ) {}
}
