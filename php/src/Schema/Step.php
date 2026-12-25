<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Step extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Step'];

    protected const array SPREADS = ['visibility'];

    /**
     * @param  list<Component>  $children
     * @param  Map<int>|Absent  $columns
     */
    public function __construct(
        public array $children,
        public string $key,
        public string $label,
        public Visibility $visibility = new Visibility,
        public Map|Absent $columns = Absent::Property,
        public string|Absent $description = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
    ) {}
}
