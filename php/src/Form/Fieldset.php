<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\Fieldset as Schema;
use Halogen\Support\Responsive;

/** Groups fields under a label, in two columns unless `columns()` says otherwise. */
final class Fieldset extends Layout
{
    use HoldsComponents, TakesInlineLabel, TakesLayoutColumns, TakesPlace;

    private false|Absent $contained = Absent::Property;

    private function __construct(private readonly string $label) {}

    public static function make(string $label): self
    {
        return new self($label);
    }

    public function withoutBorder(): self
    {
        $this->contained = false;

        return $this;
    }

    protected function draw(array $children, ShownForm $form): Schema
    {
        return new Schema(
            children: $children,
            label: $this->label,
            visibility: $this->shown->toSchema(),
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
            columns: $this->columns ?? Responsive::columns(2),
            contained: $this->contained,
            inlineLabel: $this->inlineLabel,
        );
    }
}
