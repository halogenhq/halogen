<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\BuiltinComponent;
use Halogen\Schema\EntryBase;
use Halogen\Schema\Map;
use Halogen\Support\Name;
use Halogen\Support\Responsive;
use Illuminate\Database\Eloquent\Model;

/** A value of the record on its View page. */
abstract class Entry
{
    public private(set) ?string $ability = null;

    private ?string $label = null;

    private bool $hasHiddenLabel = false;

    private bool $hasInlineLabel = false;

    private ?string $placeholder = null;

    private ?string $helperText = null;

    private ?string $tooltip = null;

    /** @var Map<'full'|int>|null */
    private ?Map $columnSpan = null;

    /** @param Column<Model, mixed> $column */
    final protected function __construct(public readonly Column $column) {}

    /** @return list<ValueKind> */
    abstract public function accepts(): array;

    /** @internal */
    abstract public function toSchema(): BuiltinComponent;

    /**
     * What the entry asks for that it can't have, for the boot check.
     *
     * @internal
     *
     * @return list<string>
     */
    abstract public function problems(): array;

    public function name(): string
    {
        return $this->column->name();
    }

    /** Replaces the label that the column's name gives. */
    public function label(string $label): static
    {
        $this->label = $label;

        return $this;
    }

    public function hiddenLabel(): static
    {
        $this->hasHiddenLabel = true;

        return $this;
    }

    /** Puts the label beside the value rather than above it. */
    public function inlineLabel(): static
    {
        $this->hasInlineLabel = true;

        return $this;
    }

    /** What an empty value shows. */
    public function placeholder(string $placeholder): static
    {
        $this->placeholder = $placeholder;

        return $this;
    }

    public function helperText(string $text): static
    {
        $this->helperText = $text;

        return $this;
    }

    public function tooltip(string $tooltip): static
    {
        $this->tooltip = $tooltip;

        return $this;
    }

    public function columnSpan(int $columns): static
    {
        $this->columnSpan = Responsive::counts($columns);

        return $this;
    }

    public function columnSpanFull(): static
    {
        $this->columnSpan = new Map(['default' => 'full']);

        return $this;
    }

    public function visibleFor(string $ability): static
    {
        $this->ability = $ability;

        return $this;
    }

    protected function base(): EntryBase
    {
        return new EntryBase(
            label: $this->label ?? (new Name($this->name()))->label(),
            name: $this->name(),
            columnSpan: $this->columnSpan ?? Absent::Property,
            helperText: $this->helperText ?? Absent::Property,
            hiddenLabel: $this->hasHiddenLabel ?: Absent::Property,
            inlineLabel: $this->hasInlineLabel ?: Absent::Property,
            placeholder: $this->placeholder ?? Absent::Property,
            tooltip: $this->tooltip ?? Absent::Property,
        );
    }
}
