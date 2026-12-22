<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class FormattedValue extends WireObject
{
    public function __construct(
        public ValueFormat $format,
        public float|int|string $value,
    ) {}
}
