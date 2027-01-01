<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Importer extends WireObject
{
    /**
     * @param  list<ImportColumn>  $columns
     * @param  list<Component>|Absent  $options
     */
    public function __construct(
        public array $columns,
        public int $maxRows,
        public int|Absent $headerOffset = Absent::Property,
        public string|Absent $csvEncoding = Absent::Property,
        public array|Absent $options = Absent::Property,
    ) {}
}
