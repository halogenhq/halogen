<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\Alignment;
use Halogen\Schema\RepeaterColumn;

/** A column of a repeater whose items are the rows of a table. */
final class TableColumn
{
    private bool $isMarkedAsRequired = false;

    private bool $hasHiddenLabel = false;

    private bool $isWrapped = false;

    private ?Alignment $alignment = null;

    private ?string $width = null;

    private function __construct(private readonly string $label) {}

    public static function make(string $label): self
    {
        return new self($label);
    }

    public function markAsRequired(): self
    {
        $this->isMarkedAsRequired = true;

        return $this;
    }

    /** Leaves the label to screen readers. */
    public function hiddenHeaderLabel(): self
    {
        $this->hasHiddenLabel = true;

        return $this;
    }

    public function wrapHeader(): self
    {
        $this->isWrapped = true;

        return $this;
    }

    public function alignment(Alignment $alignment): self
    {
        $this->alignment = $alignment;

        return $this;
    }

    /** A CSS width, such as `12rem`. */
    public function width(string $width): self
    {
        $this->width = $width;

        return $this;
    }

    /** @internal */
    public function toSchema(): RepeaterColumn
    {
        return new RepeaterColumn(
            $this->label,
            alignment: $this->alignment ?? Absent::Property,
            hiddenHeaderLabel: $this->hasHiddenLabel ?: Absent::Property,
            required: $this->isMarkedAsRequired ?: Absent::Property,
            width: $this->width ?? Absent::Property,
            wrapHeader: $this->isWrapped ?: Absent::Property,
        );
    }
}
