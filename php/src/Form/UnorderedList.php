<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\UnorderedList as Schema;

/** A list of texts between the fields. */
final class UnorderedList extends Layout
{
    use TakesPlace;

    /** @param list<string> $items */
    private function __construct(private readonly array $items) {}

    /** @param list<string> $items */
    public static function make(array $items): self
    {
        return new self($items);
    }

    /** @internal */
    protected function draw(array $children, ShownForm $form): Schema
    {
        return new Schema(
            items: $this->items,
            visibility: $this->shown->toSchema(),
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
        );
    }
}
