<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class TextColor extends WireObject
{
    public function __construct(
        public string $color,
        public string $darkColor,
        public string $name,
        public string|Absent $label = Absent::Property,
    ) {}
}
