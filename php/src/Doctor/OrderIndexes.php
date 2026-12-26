<?php

declare(strict_types=1);

namespace Halogen\Doctor;

use Halogen\Eloquent\Dialect;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/**
 * The indexes of a table with the direction and the expression of each part, which Laravel's `getIndexes()` leaves out.
 *
 * @internal
 */
final readonly class OrderIndexes
{
    /** @param list<non-empty-list<string>> $indexes */
    private function __construct(private array $indexes, private bool $namesExpressions) {}

    public static function of(Model $model): self
    {
        $engine = Dialect::engine($model->newQuery());
        $connection = $model->getConnection();
        $table = $connection->getTablePrefix().$model->getTable();
        $rows = match ($engine) {
            'pgsql' => $connection->select(<<<'SQL'
                select i.indexrelid as name, pg_get_expr(i.indpred, i.indrelid) as kept,
                    coalesce(a.attname::text, pg_get_indexdef(i.indexrelid, k.n, true)) as part,
                    pg_index_column_has_property(i.indexrelid, k.n, 'desc')::int as is_descending,
                    pg_index_column_has_property(i.indexrelid, k.n, 'nulls_first')::int as is_nulls_first
                from pg_index i cross join lateral generate_series(1, i.indnkeyatts::int) as k(n)
                left join pg_attribute a on a.attrelid = i.indrelid and a.attnum = i.indkey[k.n - 1]
                where i.indrelid = to_regclass(?) and i.indisvalid order by 1, k.n
                SQL, [$connection->getQueryGrammar()->wrapTable($model->getTable())]),
            'mysql', 'mariadb' => $connection->select(
                'select index_name as name, null as kept, concat('.($engine === 'mysql' ? 'coalesce(column_name, expression)' : 'column_name').", if(sub_part is null, '', ' prefix')) as part, "
                ."(collation <=> 'D') as is_descending, not (collation <=> 'D') as is_nulls_first "
                .'from information_schema.statistics where table_schema = database() and table_name = ? order by index_name, seq_in_index',
                [$table],
            ),
            'sqlite' => $connection->select(<<<'SQL'
                select l.name as name, case when l.partial then (select sql from sqlite_master where type = 'index' and name = l.name) end as kept,
                    coalesce(x.name, '') as part, x."desc" as is_descending, 1 - x."desc" as is_nulls_first
                from pragma_index_list(?) l, pragma_index_xinfo(l.name) x where x.key = 1 order by l.name, x.seqno
                SQL, [$table]),
            default => [],
        };
        $trashed = method_exists($model, 'getDeletedAtColumn') ? $model->getDeletedAtColumn() : null;
        $indexes = [];
        foreach ($rows as $row) {
            $row = array_map(fn (mixed $value): string => is_scalar($value) ? (string) $value : '', (array) $row);
            // A partial index serves the list where it leaves out the trash alone.
            if ($row['kept'] !== '' && (! is_string($trashed) || self::comparable(Str::afterLast(strtolower($row['kept']), 'where ')) !== "{$trashed} is null")) {
                continue;
            }
            $isDescending = $row['is_descending'] === '1';
            $isPlaced = ($row['is_nulls_first'] === '1') !== ($isDescending === ($engine === 'pgsql'));
            $indexes[$row['name']][] = self::comparable($row['part']).($isPlaced ? ' nulls' : '').($isDescending ? ' desc' : '');
        }

        $key = self::comparable($model->getKeyName());
        if ($engine !== 'pgsql') {
            // These end each index in the key, and SQLite lists none for the key itself.
            $indexes = array_map(fn (array $index): array => in_array($key, $index, true) || in_array("{$key} desc", $index, true) ? $index : [...$index, $key], [...array_values($indexes), [$key]]);
        }

        return new self(array_values($indexes), $engine !== 'sqlite');
    }

    /**
     * Whether an index holds the parts one after another, forward or backward, behind the column that every query of the list
     * compares with one value.
     *
     * @param  list<string>  $order
     */
    public function hold(?string $owner, array $order): bool
    {
        $order = array_map(self::comparable(...), $order);
        if (! $this->namesExpressions) {
            $order = array_map(fn (string $part): string => preg_replace('/^.* is null/', '', $part) ?? $part, $order);
        }
        $reversed = array_map(fn (string $part): string => str_ends_with($part, ' desc') ? Str::chopEnd($part, ' desc') : "{$part} desc", $order);

        return array_any($this->indexes, function (array $index) use ($owner, $order, $reversed): bool {
            if ($owner !== null && Str::chopEnd($index[0], ' desc') !== self::comparable($owner)) {
                return false;
            }
            $parts = array_slice($index, $owner === null ? 0 : 1, count($order));

            return $parts === $order || $parts === $reversed;
        });
    }

    private static function comparable(string $sql): string
    {
        return strtolower(trim(str_replace(['"', '`', '(', ')'], '', $sql)));
    }
}
