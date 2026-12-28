<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\AggregateFunction;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\ValueKind;
use Halogen\Form\ShownForm;
use Halogen\Schema\Absent;
use Halogen\Schema\EntryBase;
use Halogen\Schema\ProgressEntry as Schema;
use Halogen\Support\FillsBar;

/** Shows a number beside a bar that fills as it nears a maximum. */
final class ProgressEntry extends Entry
{
    use FillsBar;

    /** @param ModelColumn<*, int|float|numeric-string> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /**
     * How many records the relation relates, of those that the user reaches. An infolist alone takes it.
     *
     * @param  Relation<*>  $relation
     */
    public static function count(Relation $relation): self
    {
        return new self(new Aggregate(AggregateFunction::Count, $relation));
    }

    /**
     * What a column of the related records that the user reaches adds up to. An infolist alone takes it.
     *
     * @param  RelatedColumn<*, int|float|numeric-string>  $column
     */
    public static function sum(RelatedColumn $column): self
    {
        return new self(new Aggregate(AggregateFunction::Sum, $column));
    }

    public function accepts(): array
    {
        return [ValueKind::Number];
    }

    /** @internal */
    public function problems(): array
    {
        return [...parent::problems(), ...$this->barProblems()];
    }

    /** @internal */
    protected function draw(EntryBase $base, ShownForm $form): Schema
    {
        return new Schema($base, color: $this->color ?? Absent::Property, maxValue: $this->fixedMaximum(), thresholds: $this->barThresholds());
    }
}
