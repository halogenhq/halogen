<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Illuminate\Database\Eloquent\Model;

abstract class Field
{
    public private(set) ?string $ability = null;

    /** @param Column<Model, mixed>|RelatedColumn<*, mixed> $column */
    final protected function __construct(public readonly Column|RelatedColumn $column) {}

    /** @return list<ValueKind> */
    abstract public function accepts(): array;

    public function visibleFor(string $ability): static
    {
        $this->ability = $ability;

        return $this;
    }
}
