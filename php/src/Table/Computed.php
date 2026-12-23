<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

/**
 * A value that PHP computes of a record, under a name that no column of the model has.
 *
 * @internal
 */
final readonly class Computed
{
    public function __construct(private string $name, public Closure $state) {}

    /**
     * The value that one call loads for a record alone, as a list loads those of a page.
     *
     * @template TModel of Model
     *
     * @param  Closure(Collection<int, TModel>): iterable<array-key, mixed>  $load
     */
    public static function loaded(string $name, Closure $load): self
    {
        return new self($name, function (Model $record) use ($load): mixed {
            /** @var Collection<int, TModel> $records */
            $records = new Collection([$record]);
            /** @var array-key $key */
            $key = $record->getKey();
            $loaded = $record->exists ? $load($records) : [];

            return (is_array($loaded) ? $loaded : iterator_to_array($loaded))[$key] ?? null;
        });
    }

    public function name(): string
    {
        return $this->name;
    }
}
