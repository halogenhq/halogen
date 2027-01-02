<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\Fieldset as Schema;
use Halogen\Support\Responsive;

/** Groups fields under a label, in two columns unless `columns()` says otherwise. */
final class Fieldset extends Layout
{
    use EditsRelatedRecord, HoldsComponents, LocksFields, TakesInlineLabel, TakesLayoutColumns, TakesPlace;

    private false|Absent $contained = Absent::Property;

    private string $label = '';

    private function __construct() {}

    public static function make(string $label): self
    {
        return (new self)->label($label);
    }

    /** The legend, which names the related record too. One over a related record has the name of its relation unless set. */
    public function label(string $label): self
    {
        $this->label = $label;
        $this->record?->label($label);

        return $this;
    }

    public function withoutBorder(): self
    {
        $this->contained = false;

        return $this;
    }

    /** @internal */
    protected function draw(array $children, ShownForm $form): Schema
    {
        return new Schema(
            children: $children,
            label: $this->record?->resolvedLabel() ?? $this->label,
            visibility: $this->shown->toSchema(),
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
            columns: $this->columns ?? Responsive::columns(2),
            contained: $this->contained,
            inlineLabel: $this->inlineLabel,
            relationship: $this->relationship(),
        );
    }
}
