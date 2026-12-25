<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class OpenFilter extends WireObject implements Filter
{
    protected const array SPREADS = ['extra'];

    /** @param  Map<mixed>  $extra */
    public function __construct(
        public string $component,
        public string $label,
        public string $name,
        public Map $extra = new Map,
        public bool|Absent $alwaysOn = Absent::Property,
        public bool|Absent $promoted = Absent::Property,
    ) {}
}
