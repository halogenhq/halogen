<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class CustomFilter extends WireObject implements Filter
{
    protected const array TAGS = ['custom' => 'filter'];

    public function __construct(
        public string $component,
        public string $label,
        public string $name,
        public mixed $props,
        public bool|Absent $alwaysOn = Absent::Property,
        public bool|Absent $promoted = Absent::Property,
    ) {}
}
