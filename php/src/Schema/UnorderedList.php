<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class UnorderedList extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'UnorderedList'];

    protected const array SPREADS = ['visibility'];

    /**
     * @param  Map<int>|Absent  $columnOrder
     * @param  Map<'full'|int>|Absent  $columnSpan
     * @param  Map<int>|Absent  $columnStart
     * @param  list<string>  $items
     */
    public function __construct(
        public array $items,
        public Visibility $visibility = new Visibility,
        public Map|Absent $columnOrder = Absent::Property,
        public Map|Absent $columnSpan = Absent::Property,
        public Map|Absent $columnStart = Absent::Property,
    ) {}
}
