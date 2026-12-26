<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Eloquent\Sql;
use Halogen\Support\RecordKey;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Pagination\LengthAwarePaginator;

/**
 * A page of a list by its number, with as few counts and as short an offset as show the same.
 *
 * @internal
 */
final readonly class NumberedPage
{
    /**
     * @param  Builder<Model>  $matching
     * @param  Closure(Builder<Model>): Builder<Model>  $ordered  With what the columns show of other tables.
     * @param  Closure(Builder<Model>): (Builder<Model>|null)  $keys  In the same order, where it needs no more than the keys.
     * @param  Closure(Builder<Model>): Builder<Model>  $loaded  With what the columns show of other tables, in no order.
     * @param  int|null  $carried  The total that another page of the list counted.
     * @param  int|null  $limit  The most records to count.
     */
    public function __construct(private Builder $matching, private Closure $ordered, private Closure $keys, private Closure $loaded, private int $size, private ?int $carried, private ?int $limit) {}

    /** @return LengthAwarePaginator<int, Model> */
    public function read(int $number): LengthAwarePaginator
    {
        if ($this->limit !== null) {
            return $this->limited($number, $this->limit);
        }
        // The end of a list whose total changed would be another.
        $total = $this->carried !== null && ! self::isInSecondHalf($this->offset($number, $this->carried), $this->carried) ? $this->carried : $this->count();
        [$number, $records] = $this->window($number, $total);
        if ($records->count() !== min($this->size, $total - ($number - 1) * $this->size)) {
            $total = $this->count();
            [$number, $records] = $this->window($number, $total);
        }

        return $this->page($records, $total, $number);
    }

    /**
     * Past the limit the total is what the list is known to hold: the records up to this page, and one more where another
     * page follows.
     *
     * @return LengthAwarePaginator<int, Model>
     */
    private function limited(int $number, int $limit): LengthAwarePaginator
    {
        $total = $this->carried !== null && $number > 1 ? min($this->carried, $limit + 1) : $this->count($limit + 1);
        $offset = ($number - 1) * $this->size;
        $records = $this->from($offset, $this->size + 1);
        if ($records->isEmpty() && $number > 1) {
            $total = $this->count($limit + 1);
            if ($total <= $limit) {
                [$number, $records] = $this->window($number, $total);

                return $this->page($records, $total, $number);
            }
        }

        return $this->page($records->take($this->size), $total > $limit ? max($limit + 1, $offset + $records->count()) : $total, $number);
    }

    /** @return array{int, Collection<int, Model>} */
    private function window(int $number, int $total): array
    {
        $offset = $this->offset($number, $total);
        $number = intdiv($offset, $this->size) + 1;
        if (self::isInSecondHalf($offset, $total)) {
            $length = min($this->size, $total - $offset);
            $records = $this->from($total - $offset - $length, $length, isReversed: true);
            if ($records !== null) {
                return [$number, new Collection($records->reverse()->values()->all())];
            }
        }

        return [$number, $this->from($offset, $this->size)];
    }

    /**
     * An engine computes what a query selects for the rows that the offset skips too, so past the first page the keys come
     * first and their records after them.
     *
     * @return ($isReversed is true ? Collection<int, Model>|null : Collection<int, Model>) Null for an order that nothing turns around.
     */
    private function from(int $offset, int $limit, bool $isReversed = false): ?Collection
    {
        $keys = $offset === 0 && ! $isReversed ? null : ($this->keys)(clone $this->matching);
        $query = $keys ?? ($this->ordered)(clone $this->matching);
        if ($isReversed && ! self::reverse($query)) {
            return null;
        }
        $query->offset($offset)->limit($limit);

        return $keys === null ? $query->get() : $this->ofKeys($keys->toBase()->pluck($keys->getModel()->getKeyName())->all());
    }

    /**
     * @param  array<mixed>  $keys
     * @return Collection<int, Model>
     */
    private function ofKeys(array $keys): Collection
    {
        if ($keys === []) {
            return new Collection;
        }
        $places = array_flip(array_filter($keys, fn (mixed $key): bool => is_int($key) || is_string($key)));

        return ($this->loaded)(clone $this->matching)->whereKey($keys)->get()->sortBy(fn (Model $record): int => $places[RecordKey::of($record->getRawOriginal($record->getKeyName()))] ?? 0)->values();
    }

    /** Past the last page is the last, since the records that filled one may be gone. */
    private function offset(int $number, int $total): int
    {
        return (min($number, max(1, intdiv($total + $this->size - 1, $this->size))) - 1) * $this->size;
    }

    private static function isInSecondHalf(int $offset, int $total): bool
    {
        return $offset > 0 && $offset < $total && $offset >= $total - intdiv($total, 2);
    }

    /**
     * Turns the order around, unless a part of it is SQL with a direction of its own.
     *
     * @param  Builder<Model>  $query
     */
    private static function reverse(Builder $query): bool
    {
        $base = $query->getQuery();
        $orders = [];
        foreach ($base->orders ?? [] as $order) {
            $column = is_array($order) ? $order['column'] ?? null : null;
            if (! is_array($order) || ! in_array($order['direction'] ?? null, ['asc', 'desc'], true) || $column instanceof Sql && $column->hasDirection) {
                return false;
            }
            $orders[] = [...$order, 'direction' => $order['direction'] === 'asc' ? 'desc' : 'asc'];
        }
        $base->orders = $orders;

        return true;
    }

    private function count(?int $limit = null): int
    {
        $query = (clone $this->matching)->toBase();
        if ($limit === null) {
            return $query->getCountForPagination();
        }
        if ($query->columns === null) {
            $query->select($this->matching->getModel()->getQualifiedKeyName());
        }

        return $query->newQuery()->fromSub($query->limit($limit), 'halogen_rows')->count();
    }

    /**
     * @param  Collection<int, Model>  $records
     * @return LengthAwarePaginator<int, Model>
     */
    private function page(Collection $records, int $total, int $number): LengthAwarePaginator
    {
        return new LengthAwarePaginator($records, $total, $this->size, $number, ['path' => request()->url()]);
    }
}
