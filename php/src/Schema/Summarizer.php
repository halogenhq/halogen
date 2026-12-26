<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Summarizer extends WireObject
{
    public function __construct(
        public SummaryKind $kind,
        public bool|Absent $icons = Absent::Property,
        public string|Absent $label = Absent::Property,
        public string|Absent $locale = Absent::Property,
        public string|Absent $name = Absent::Property,
        public bool|Absent $plain = Absent::Property,
    ) {}
}
