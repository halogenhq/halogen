<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\FusedGroup as Schema;

/** Draws fields as one control under one label, such as a city beside its postcode. */
final class FusedGroup extends Layout
{
    use HoldsComponents, LocksFields, TakesLayoutColumns, TakesPlace;

    private function __construct(private readonly string $label) {}

    public static function make(string $label): self
    {
        return new self($label);
    }

    /** @internal */
    protected function draw(array $children, ShownForm $form): Schema
    {
        return new Schema(
            children: $children,
            label: $this->label,
            visibility: $this->shown->toSchema(),
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
            columns: $this->columns ?? Absent::Property,
        );
    }
}
