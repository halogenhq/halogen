<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Resource;
use Halogen\Schema\Map;
use Halogen\Schema\ResourceRecord;
use Halogen\Support\RecordKey;
use Halogen\Table\Column;
use Halogen\Table\Computed;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

/**
 * The values of the columns that load apart from the rows, or with them on a page that asks for none once it shows.
 *
 * @internal
 */
final readonly class LazyValues
{
    public function __construct(private ResourceAccess $access, private RecordValues $values) {}

    /** @return list<TextColumn> */
    public static function columns(ListTable $table): array
    {
        return array_values(array_filter($table->columns, fn (Column $column): bool => $column instanceof TextColumn && $column->isLazy));
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<TextColumn>  $columns
     * @param  list<Model>  $records
     * @return list<array<string, mixed>>
     */
    public function of(Resource $resource, array $columns, array $records): array
    {
        $rows = array_map(fn (): array => [], $records);
        foreach ($records === [] ? [] : $columns as $column) {
            $loaded = $column->load === null ? [] : $this->loaded($column, $records);
            foreach ($records as $at => $record) {
                if (! $this->access->shows($resource, $column, $this->access->decidesByRecord($resource, $column) ? $record : null)) {
                    continue;
                }
                $value = $column->load !== null ? $loaded[$at] : ($column->column instanceof Computed ? $this->values->of($record, $column->column) : null);
                $rows[$at][$column->name()] = $column->rendersHtml() ? $column->render($value) : $value;
            }
        }

        return $rows;
    }

    /**
     * What the column's one call loads for each of the records.
     *
     * @param  list<Model>  $records
     * @return list<mixed>
     */
    public function loaded(TextColumn $column, array $records): array
    {
        $loaded = $column->load === null || $records === [] ? null : ($column->load)(new Collection($records));
        $loaded = is_iterable($loaded) ? iterator_to_array($loaded) : [];

        return array_map(function (Model $record) use ($loaded): mixed {
            $key = $record->getKey();

            return $this->values->computed(is_int($key) || is_string($key) ? $loaded[$key] ?? null : null);
        }, $records);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Model>  $records
     * @return Map<ResourceRecord>
     */
    public function byRecord(Resource $resource, ListTable $table, array $records): Map
    {
        $keys = array_map(fn (Model $record): string => (string) RecordKey::of($record->getRouteKey()), $records);

        return new Map(array_combine($keys, array_map(fn (array $values): ResourceRecord => new ResourceRecord($values), $this->of($resource, self::columns($table), $records))));
    }
}
