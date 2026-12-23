<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Schema\Absent;
use Halogen\Schema\FilterIndicator;

/** A chip above the list that says what a filter keeps. */
final class Indicator
{
    private bool $isRemovable = false;

    private ?string $field = null;

    private function __construct(private readonly string $label) {}

    public static function make(string $label): self
    {
        return new self($label);
    }

    /** Lets the user clear the filter from the chip. */
    public function removable(): self
    {
        $this->isRemovable = true;

        return $this;
    }

    /**
     * Lets the user clear one field of the filter from the chip, and keep the others.
     *
     * @param  Column<Input, mixed>  $field
     */
    public function removing(Column $field): self
    {
        $this->isRemovable = true;
        $this->field = $field->name();

        return $this;
    }

    /** @internal */
    public function toSchema(): FilterIndicator
    {
        return new FilterIndicator($this->label, $this->field ?? Absent::Property, $this->isRemovable ?: Absent::Property);
    }
}
