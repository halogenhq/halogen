<?php

declare(strict_types=1);

namespace Halogen\Table;

/**
 * How a column sorts beyond its direction.
 *
 * @internal
 */
final readonly class Ordering
{
    public function __construct(public Nulls $nulls = Nulls::Last, public Collation $collation = Collation::CaseInsensitive) {}

    public function isDefault(): bool
    {
        return $this->nulls === Nulls::Last && $this->collation === Collation::CaseInsensitive;
    }
}
