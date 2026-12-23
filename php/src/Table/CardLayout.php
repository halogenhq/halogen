<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Schema\ColumnLayout;

/** A part of the card that a list shows of each record in place of a row, once `Table::make()` holds one. */
abstract class CardLayout implements Laid
{
    /** @param list<Column|self> $components */
    final protected function __construct(private readonly array $components) {}

    /** @param list<Column|self> $components */
    public static function make(array $components): static
    {
        return new static($components);
    }

    /** @internal */
    public function columns(): array
    {
        return array_merge([], ...array_map(fn (Column|self $part): array => $part->columns(), $this->components));
    }

    /** @internal */
    public function laid(array $shown): ?ColumnLayout
    {
        $parts = array_values(array_filter(array_map(fn (Column|self $part): ?ColumnLayout => $part->laid($shown), $this->components)));

        return $parts === [] ? null : $this->holding($parts);
    }

    /** @param non-empty-list<ColumnLayout> $components */
    abstract protected function holding(array $components): ColumnLayout;
}
