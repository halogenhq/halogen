<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class NamedImage extends WireObject
{
    public function __construct(
        public string $name,
        public string|Absent $url = Absent::Property,
        public string|Absent $caption = Absent::Property,
    ) {}
}
