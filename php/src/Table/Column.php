<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Illuminate\Database\Eloquent\Model;

abstract class Column
{
    public private(set) ?string $ability = null;

    /** @param ModelColumn<Model, mixed>|RelatedColumn<*, mixed> $column */
    final protected function __construct(public readonly ModelColumn|RelatedColumn $column) {}

    /** @return list<ValueKind> */
    abstract public function accepts(): array;

    public function visibleFor(string $ability): static
    {
        $this->ability = $ability;

        return $this;
    }
}
