<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\AggregateFunction;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\CardRole;
use Halogen\Schema\ProgressColumn as Schema;
use Halogen\Support\FillsBar;
use Illuminate\Database\Eloquent\Model;

/** Shows a number beside a bar that fills as it nears a maximum. */
final class ProgressColumn extends Column
{
    use FillsBar, SummarizesValues;

    private ?string $placeholder = null;

    /** @param ModelColumn<Model, int|float|numeric-string> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /**
     * How many records the relation relates.
     *
     * @param  Relation<*>  $relation
     */
    public static function count(Relation $relation): self
    {
        return new self(new Aggregate(AggregateFunction::Count, $relation));
    }

    /** @param RelatedColumn<*, int|float|numeric-string> $column What to add up of the related records. */
    public static function sum(RelatedColumn $column): self
    {
        return new self(new Aggregate(AggregateFunction::Sum, $column));
    }

    /** What an empty value shows. */
    public function placeholder(string $placeholder): self
    {
        $this->placeholder = $placeholder;

        return $this;
    }

    /**
     * What shows under each bar, or null for nothing.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): (string|null)  $description
     */
    public function descriptionUsing(Closure $description): self
    {
        $this->cellDescription = $description;

        return $this;
    }

    /**
     * What each cell shows on hover and focus, or null for nothing.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): (string|null)  $tooltip
     */
    public function tooltipUsing(Closure $tooltip): self
    {
        $this->cellTooltip = $tooltip;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Number];
    }

    /** @internal */
    public function problems(): array
    {
        return [...parent::problems(), ...$this->barProblems(), ...$this->summaryProblems()];
    }

    /** @internal */
    public function toSchema(CardRole|Absent $card): Schema
    {
        return new Schema($this->base($card), color: $this->color ?? Absent::Property, maxValue: $this->fixedMaximum(), placeholder: $this->placeholder ?? Absent::Property, summarizers: $this->summaries(), thresholds: $this->barThresholds());
    }
}
