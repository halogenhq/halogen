<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Halogen\Schema\Absent;
use Halogen\Schema\Alignment;
use Halogen\Schema\RepeatableEntryColumn;

/** A column of a repeated entry's table, which heads the cells of one of its entries. */
final class TableColumn
{
    private bool $hasHiddenHeaderLabel = false;

    private bool $wrapsHeader = false;

    private ?Alignment $alignment = null;

    private ?string $width = null;

    private function __construct(private readonly string $label) {}

    public static function make(string $label): self
    {
        return new self($label);
    }

    /** Reads the header out to screen readers alone. */
    public function hiddenHeaderLabel(): self
    {
        $this->hasHiddenHeaderLabel = true;

        return $this;
    }

    public function wrapHeader(): self
    {
        $this->wrapsHeader = true;

        return $this;
    }

    public function alignment(Alignment $alignment): self
    {
        $this->alignment = $alignment;

        return $this;
    }

    /** The CSS width, as in `40%` or `12rem`. */
    public function width(string $width): self
    {
        $this->width = $width;

        return $this;
    }

    /** @internal */
    public function toSchema(): RepeatableEntryColumn
    {
        return new RepeatableEntryColumn(
            $this->label,
            alignment: $this->alignment ?? Absent::Property,
            hiddenHeaderLabel: $this->hasHiddenHeaderLabel ?: Absent::Property,
            width: $this->width ?? Absent::Property,
            wrapHeader: $this->wrapsHeader ?: Absent::Property,
        );
    }
}
