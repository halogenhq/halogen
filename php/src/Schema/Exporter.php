<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Exporter extends WireObject
{
    /**
     * @param  list<ExportColumn>  $columns
     * @param  Map<string>|Absent  $formatLabels
     * @param  list<string>  $formats
     * @param  list<Component>|Absent  $options
     * @param  Map<Map<list<IconElement>>|list<SelectOption>|string>|Absent  $optionLabels
     */
    public function __construct(
        public array $columns,
        public array $formats,
        public Map|Absent $formatLabels = Absent::Property,
        public array|Absent $options = Absent::Property,
        public Map|Absent $optionLabels = Absent::Property,
    ) {}
}
