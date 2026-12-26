<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Callout extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Callout'];

    protected const array SPREADS = ['visibility'];

    /**
     * @param  Map<int>|Absent  $columnOrder
     * @param  Map<'full'|int>|Absent  $columnSpan
     * @param  Map<int>|Absent  $columnStart
     * @param  list<FormAction>|Absent  $controlActions
     * @param  list<FormAction>|Absent  $footerActions
     */
    public function __construct(
        public string $heading,
        public Visibility $visibility = new Visibility,
        public Color|CustomColor|Absent $color = Absent::Property,
        public Map|Absent $columnOrder = Absent::Property,
        public Map|Absent $columnSpan = Absent::Property,
        public Map|Absent $columnStart = Absent::Property,
        public array|Absent $controlActions = Absent::Property,
        public string|Absent $description = Absent::Property,
        public array|Absent $footerActions = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public Status|Absent $status = Absent::Property,
    ) {}
}
