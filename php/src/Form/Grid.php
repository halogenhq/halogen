<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Grid as Schema;
use Halogen\Support\Responsive;

/** Lays fields out in columns, two unless `columns()` says otherwise. */
final class Grid extends Layout
{
    use HoldsComponents, LocksFields, TakesInlineLabel, TakesLayoutColumns, TakesPlace;

    private function __construct() {}

    public static function make(): self
    {
        return new self;
    }

    /** @internal */
    protected function draw(array $children, ShownForm $form): Schema
    {
        return new Schema(
            children: $children,
            visibility: $this->shown->toSchema(),
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
            columns: $this->columns ?? Responsive::columns(2),
            inlineLabel: $this->inlineLabel,
        );
    }
}
