<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Actions extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Actions'];

    protected const array SPREADS = ['visibility'];

    /**
     * @param  list<FormAction>  $actions
     * @param  Map<int>|Absent  $columnOrder
     * @param  Map<'full'|int>|Absent  $columnSpan
     * @param  Map<int>|Absent  $columnStart
     */
    public function __construct(
        public array $actions,
        public Visibility $visibility = new Visibility,
        public Map|Absent $columnOrder = Absent::Property,
        public Map|Absent $columnSpan = Absent::Property,
        public Map|Absent $columnStart = Absent::Property,
    ) {}
}
