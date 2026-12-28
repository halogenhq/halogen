<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use DateTimeInterface;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Schema\Absent;
use Halogen\Schema\CardRole;
use Halogen\Schema\SparklineColumn as Schema;
use Halogen\Support\DrawsTrend;
use Halogen\Widgets\RelatedTrend;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

/** Draws numbers in the order of time as a line without axes. */
final class SparklineColumn extends Column
{
    use DrawsTrend;

    private ?string $placeholder = null;

    /**
     * Draws how many related records each of the last 30 days has, of those that the user reaches.
     *
     * @param  RelatedColumn<*, DateTimeInterface>  $date
     */
    public static function trend(RelatedColumn $date): self
    {
        return new self(new RelatedTrend($date));
    }

    /**
     * Draws numbers that another service holds, the oldest first, by the record's key. One call loads those of a page, after
     * its rows show.
     *
     * @template TModel of Model
     *
     * @param  Closure(Collection<int, TModel>): iterable<array-key, iterable<mixed, int|float>>  $load
     */
    public static function loaded(string $name, Closure $load): self
    {
        $column = new self(new Computed($name, fn (): null => null));
        [$column->load, $column->isLazy] = [$load, true];

        return $column;
    }

    /** What a record without numbers shows. */
    public function placeholder(string $placeholder): self
    {
        $this->placeholder = $placeholder;

        return $this;
    }

    public function accepts(): array
    {
        return [];
    }

    /** @internal */
    public function problems(): array
    {
        return [
            ...parent::problems(),
            ...$this->trendProblems(),
            ...($this->isSortable && $this->column instanceof RelatedTrend ? ["can't be sortable(), since a line has no order."] : []),
        ];
    }

    /** @internal */
    public function present(mixed $value): mixed
    {
        return is_iterable($value) ? iterator_to_array($value, false) : null;
    }

    /** @internal */
    public function toSchema(CardRole|Absent $card): Schema
    {
        return new Schema($this->base($card), color: $this->color ?? Absent::Property, lazy: $this->isLazy ?: Absent::Property, placeholder: $this->placeholder ?? Absent::Property);
    }
}
