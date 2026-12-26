<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FilterRelationship extends WireObject
{
    public function __construct(
        public string $name,
        public string $titleAttribute,
    ) {}
}
