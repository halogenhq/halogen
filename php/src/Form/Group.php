<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\Group as Schema;

/** Shows, hides and places fields together, with nothing drawn around them. */
final class Group extends Layout
{
    use EditsRelatedRecord, HoldsComponents, LocksFields, TakesInlineLabel, TakesLayoutColumns, TakesPlace;

    private false|Absent $grow = Absent::Property;

    private function __construct() {}

    public static function make(): self
    {
        return new self;
    }

    /** Names the related record where the panel speaks of it, as in a conflict of two saves. Its relation's name does unless set. */
    public function label(string $label): self
    {
        $this->record?->label($label);

        return $this;
    }

    /** Keeps it as wide as its content in a Flex, beside what takes the rest. */
    public function withoutGrow(): self
    {
        $this->grow = false;

        return $this;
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
            columns: $this->columns ?? Absent::Property,
            grow: $this->grow,
            inlineLabel: $this->inlineLabel,
            relationship: $this->relationship(),
        );
    }
}
