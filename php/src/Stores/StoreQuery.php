<?php

declare(strict_types=1);

namespace Halogen\Stores;

use Halogen\Support\RecordKey;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Arr;
use LogicException;

/**
 * What the panel asks of a resource's records one by one, answered by the store. It finds by the key alone, and refuses any
 * other condition, which would keep nothing out.
 *
 * @internal
 *
 * @template TRecord of Model
 *
 * @extends Builder<TRecord>
 */
final class StoreQuery extends Builder
{
    /** @var list<string>|null */
    private ?array $keys = null;

    /** @param RecordStore<TRecord> $store */
    public function __construct(private readonly RecordStore $store, StoreConnection $connection)
    {
        parent::__construct($connection->query());
        $this->setModel(new ($store->model()));
    }

    public function whereKey($id): static
    {
        $keys = array_map(fn (mixed $key): string => (string) RecordKey::of($key), array_values(Arr::wrap($id)));
        $this->keys = $this->keys === null ? $keys : array_values(array_intersect($this->keys, $keys));

        return $this;
    }

    /** @return array<int, TRecord> */
    public function getModels($columns = ['*']): array
    {
        if ($this->keys === null || $this->getQuery()->wheres !== []) {
            throw new LogicException($this->store::class.' finds a record by its key, and the panel asked by another condition.');
        }
        $found = [];
        foreach (array_unique($this->keys) as $key) {
            $record = $this->store->reach($key);
            if ($record !== null) {
                $found[] = StoredRecord::of($record);
            }
        }

        return $found;
    }

    public function exists(): bool
    {
        return $this->getModels() !== [];
    }
}
