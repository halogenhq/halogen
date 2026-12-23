<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\Group as Schema;

/** Shows, hides and places fields together, with nothing drawn around them. */
final class Group extends Layout
{
    use HoldsComponents, TakesInlineLabel, TakesLayoutColumns, TakesPlace;

    private false|Absent $grow = Absent::Property;

    private function __construct() {}

    public static function make(): self
    {
        return new self;
    }

    /** Keeps it as wide as its content in a Flex, beside what takes the rest. */
    public function withoutGrow(): self
    {
        $this->grow = false;

        return $this;
    }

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
        );
    }
}
