<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Infolist extends WireObject
{
    /**
     * @param  Map<int>  $columns
     * @param  list<Component>  $components
     */
    public function __construct(
        public Map $columns,
        public array $components,
        public FormLocales|Absent $locales = Absent::Property,
    ) {}
}
