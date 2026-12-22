<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class DeriveFrom extends WireObject
{
    public function __construct(
        public string $field,
        public Derive|DeriveTemplate $using,
    ) {}
}
