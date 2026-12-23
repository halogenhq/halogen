<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Closure;
use DateTimeInterface;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Form\ShownForm;
use Halogen\Schema\Absent;
use Halogen\Schema\EntryBase;
use Halogen\Schema\SparklineEntry as Schema;
use Halogen\Support\DrawsTrend;
use Halogen\Table\Computed;
use Halogen\Widgets\RelatedTrend;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

/** Draws numbers in the order of time as a line without axes. An infolist alone takes it. */
final class SparklineEntry extends Entry
{
    use DrawsTrend;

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
     * Draws numbers that another service holds, the oldest first, by the record's key. A sparkline column takes the same closure.
     *
     * @template TModel of Model
     *
     * @param  Closure(Collection<int, TModel>): iterable<array-key, iterable<mixed, int|float>>  $load
     */
    public static function loaded(string $name, Closure $load): self
    {
        return new self(new Computed($name, function (Model $record) use ($load): mixed {
            /** @var Collection<int, TModel> $records */
            $records = new Collection([$record]);
            /** @var array-key $key */
            $key = $record->getKey();
            $loaded = $load($records);
            $values = (is_array($loaded) ? $loaded : iterator_to_array($loaded))[$key] ?? null;

            return is_iterable($values) ? iterator_to_array($values, false) : null;
        }));
    }

    public function accepts(): array
    {
        return [];
    }

    public function problems(): array
    {
        return [...parent::problems(), ...$this->trendProblems()];
    }

    protected function draw(EntryBase $base, ShownForm $form): Schema
    {
        return new Schema($base, color: $this->color ?? Absent::Property);
    }
}
