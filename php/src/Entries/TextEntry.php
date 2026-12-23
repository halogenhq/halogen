<?php

declare(strict_types=1);

namespace Halogen\Entries;

use BackedEnum;
use Closure;
use DateTimeInterface;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\AggregateFunction;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\ValueKind;
use Halogen\Form\ShownForm;
use Halogen\Schema\Absent;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\EntryBase;
use Halogen\Schema\IconPosition;
use Halogen\Schema\TextEntry as Schema;
use Halogen\Support\FormatsText;
use Halogen\Table\Computed;
use Illuminate\Support\Collection;

final class TextEntry extends Entry
{
    use FormatsText;

    private Color|CustomColor|null $iconColor = null;

    private ?IconPosition $iconPosition = null;

    private bool $isUnwrapped = false;

    /**
     * Shows a boolean as Yes or No. Call `list()` or `bulleted()` on a column of a list.
     *
     * @param  ModelColumn<*, string|int|float|bool|BackedEnum|DateTimeInterface|array<mixed>|Collection<array-key, mixed>>  $column
     */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /**
     * Shows a column of the related record, or of each, to a user who lists them in their own resource.
     *
     * @param  RelatedColumn<*, string|int|float|bool|BackedEnum|DateTimeInterface>  $column
     */
    public static function relationship(RelatedColumn $column): self
    {
        return new self($column);
    }

    /**
     * Shows what the closure returns for a record, under a name of its own.
     *
     * @template TRecord of object
     *
     * @param  Closure(TRecord): mixed  $state
     */
    public static function computed(string $name, Closure $state): self
    {
        return new self(new Computed($name, $state));
    }

    /**
     * How many records the relation relates, of those that the user reaches.
     *
     * @param  Relation<*>  $relation
     */
    public static function count(Relation $relation): self
    {
        return new self(new Aggregate(AggregateFunction::Count, $relation));
    }

    /**
     * Whether the relation relates any record.
     *
     * @param  Relation<*>  $relation
     */
    public static function exists(Relation $relation): self
    {
        return new self(new Aggregate(AggregateFunction::Exists, $relation));
    }

    /** @param RelatedColumn<*, int|float|numeric-string> $column */
    public static function sum(RelatedColumn $column): self
    {
        return new self(new Aggregate(AggregateFunction::Sum, $column));
    }

    /** @param RelatedColumn<*, int|float|numeric-string> $column */
    public static function avg(RelatedColumn $column): self
    {
        return new self(new Aggregate(AggregateFunction::Avg, $column));
    }

    public function iconColor(Color|CustomColor $color): self
    {
        $this->iconColor = $color;

        return $this;
    }

    public function iconPosition(IconPosition $position): self
    {
        $this->iconPosition = $position;

        return $this;
    }

    /** Keeps the text on one line, cut at the entry's edge. */
    public function withoutWrap(): self
    {
        $this->isUnwrapped = true;

        return $this;
    }

    public function accepts(): array
    {
        return match (true) {
            $this->column instanceof Aggregate => [ValueKind::Number],
            ($this->isList || $this->isBulleted) && $this->column instanceof ModelColumn => [ValueKind::Json],
            $this->separator !== null => [ValueKind::Text],
            default => [ValueKind::Text, ValueKind::Number, ValueKind::Boolean, ValueKind::Date],
        };
    }

    public function problems(): array
    {
        return [
            ...parent::problems(),
            ...$this->formatProblems(),
            ...($this->isUnwrapped && $this->lineClamp !== null ? ['keeps its text on one line, and lineClamp() takes more: keep one of the two.'] : []),
        ];
    }

    protected function draw(EntryBase $base, ShownForm $form): Schema
    {
        return new Schema(
            $base,
            $this->toFormat($this->column, $this->isUnwrapped ? false : Absent::Property),
            iconColor: $this->iconColor ?? Absent::Property,
            iconPosition: $this->iconPosition ?? Absent::Property,
        );
    }
}
