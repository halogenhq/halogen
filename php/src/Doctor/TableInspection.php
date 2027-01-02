<?php

declare(strict_types=1);

namespace Halogen\Doctor;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\TableColumns;
use Halogen\Form\Field;
use Halogen\Form\RuleKind;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\SearchMode;
use Halogen\Table\Column;
use Halogen\Table\Pagination;
use Halogen\Table\Sort;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use SortDirection;

/**
 * What a resource's list and form ask of its table, against the indexes and the rows that the table has.
 *
 * @internal
 */
final readonly class TableInspection
{
    // How many rows a table holds before a page that counts, sorts or looks them all up is slow.
    private const int LARGE = 100_000;

    private Model $model;

    /** @var list<array{columns: list<string>, unique: bool}> */
    private array $indexes;

    /** The column of the tenant or the parent, which every query of the list filters by. */
    private ?string $owner;

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  class-string<Model>|null  $tenants
     */
    public function __construct(private Resource $resource, ?string $tenants)
    {
        $this->model = new ($resource->model());
        /** @var list<array{columns: list<string>, unique: bool}> $indexes */
        $indexes = $this->model->getConnection()->getSchemaBuilder()->getIndexes($this->model->getTable());
        $this->indexes = $indexes;
        $this->owner = self::ownerKey($resource, $this->model, $tenants);
    }

    /** @return list<Finding> */
    public function findings(): array
    {
        return array_map(fn (string $text): Finding => new Finding($text), [...$this->unlimited(), ...$this->unique()]);
    }

    /** @return list<string> What a table of many rows makes slow, which is advice, and no problem of the panel's. */
    public function growth(): array
    {
        $advice = [...$this->relations(), ...$this->sorts(), ...$this->large()];

        return $advice !== [] && $this->isLarge() ? $advice : [];
    }

    private function isLarge(): bool
    {
        $connection = $this->model->getConnection();
        $rows = $connection->table($this->model->getTable())->select($this->model->getKeyName())->limit(self::LARGE);

        return $connection->query()->fromSub($rows, 'halogen_rows')->count() === self::LARGE;
    }

    /** @return list<string> */
    private function unlimited(): array
    {
        $types = array_column($this->model->getConnection()->getSchemaBuilder()->getColumns($this->model->getTable()), 'type', 'name');
        $problems = [];
        foreach ($this->resource->resolveForm()->fields as $field) {
            $isAny = ($field instanceof TextInput || $field instanceof Textarea) && $field->column instanceof ModelColumn && $field->takesAnyLength();
            // The type as the database names it, such as character varying(255).
            if ($isAny && $field->isWritable() && preg_match('/char[a-z ]*\((\d+)\)/', (string) ($types[$field->name()] ?? ''), $limit) === 1) {
                $problems[] = "{$this->at($field->name())} holds {$limit[1]} characters, but its field has no `maxLength()`, so a save with a longer text fails.";
            }
        }

        return $problems;
    }

    /** @return list<string> */
    private function unique(): array
    {
        $problems = [];
        foreach ($this->resource->resolveForm()->fields as $field) {
            if (! $this->isUnique($field) || $this->hasUniqueIndex($field->name())) {
                continue;
            }
            $with = $this->owner === null ? '' : " or on ({$this->owner}, {$field->name()})";
            $problems[] = "{$this->at($field->name())} is unique with no unique index on it alone{$with}, so two saves at once can both pass the check.";
        }

        return $problems;
    }

    private function isUnique(Field $field): bool
    {
        return $field->column instanceof ModelColumn
            && array_any($field->lookups, fn ($lookup): bool => $lookup->kind === RuleKind::Unique && $lookup->column === null && $lookup->where === null);
    }

    private function hasUniqueIndex(string $column): bool
    {
        $sets = [[$column], ...($this->owner === null ? [] : [[$this->owner, $column], [$column, $this->owner]])];

        return array_any($this->indexes, fn (array $index): bool => $index['unique'] && in_array($index['columns'], $sets, true));
    }

    /** @return list<string> */
    private function relations(): array
    {
        /** @var list<array{columns: list<string>}> $foreign */
        $foreign = $this->model->getConnection()->getSchemaBuilder()->getForeignKeys($this->model->getTable());
        $keys = array_column($foreign, 'columns');
        foreach ($this->resource->resolveForm()->fields as $field) {
            $keys[] = $field->column instanceof ModelColumn ? null : $this->keysOf($field->column->relation());
        }
        $keys[] = $this->owner === null ? null : [$this->owner];
        $unindexed = array_filter(array_unique(array_filter($keys), SORT_REGULAR), fn (array $key): bool => ! $this->isLookedUpBy($key));

        return array_values(array_map(
            fn (array $key): string => "{$this->at(implode(', ', $key))} is a relation's key with no index, which its relation managers, filters, counts and cascades look up.",
            $unindexed,
        ));
    }

    /** @return non-empty-list<string>|null */
    private function keysOf(string $name): ?array
    {
        $relation = $this->model->isRelation($name) ? $this->model->{$name}() : null;

        return match (true) {
            $relation instanceof MorphTo => [$relation->getMorphType(), $relation->getForeignKeyName()],
            $relation instanceof BelongsTo => [$relation->getForeignKeyName()],
            default => null,
        };
    }

    /** @param non-empty-list<string> $key */
    private function isLookedUpBy(array $key): bool
    {
        return array_any($this->indexes, fn (array $index): bool => array_diff($key, array_slice($index['columns'], 0, count($key))) === []);
    }

    /** @return list<string> */
    private function sorts(): array
    {
        $table = $this->resource->resolveTable();
        $sorted = [
            ...array_map(fn (Column $column): mixed => $column->isSortable ? $column->column : null, $table->columns),
            ...array_map(fn (Sort $level): mixed => $level->column, array_slice($table->defaultSort, 0, 1)),
        ];
        $translated = array_map(fn (Column $column): string => $column->name(), array_filter($table->columns, fn (Column $column): bool => $column instanceof TextColumn && $column->isTranslatable));
        $after = $this->owner === null ? 'no index' : "no index on it after [{$this->owner}]";
        $advice = [];
        foreach ($sorted as $column) {
            // The list sorts a translated column by the value of one language, which no index of the whole column helps.
            if ($column instanceof ModelColumn && ! in_array($column->name(), $translated, true) && ! $this->leadsAnIndex([...array_filter([$this->owner]), $column->name()])) {
                $advice[$column->name()] = "{$this->at($column->name())} sorts the list with {$after}, so each sort reads the whole table.";
            }
        }

        return array_values($advice);
    }

    /** @param list<string> $columns */
    private function leadsAnIndex(array $columns): bool
    {
        return array_any($this->indexes, fn (array $index): bool => array_slice($index['columns'], 0, count($columns)) === $columns);
    }

    /** @return list<string> */
    private function large(): array
    {
        $table = $this->resource->resolveTable();
        $name = $this->model->getTable();
        $rows = number_format(self::LARGE);
        $advice = [];
        $isPlain = array_all($table->defaultSort, fn (Sort $level): bool => array_all($table->columns, fn (Column $column): bool => $column->name() !== $level->name || $column->ordering()->isDefault()));
        $order = $isPlain ? $this->defaultOrder($table->defaultSort) : null;
        if ($order !== null && ! OrderIndexes::of($this->model)->hold($this->owner, $order)) {
            $index = implode(', ', array_filter([$this->owner, ...$order]));
            $advice[] = "[{$name}] holds {$rows} rows or more with no index in the list's default order, so each page sorts the rows it matches: index ({$index}).";
        }
        if ($table->searchMode === SearchMode::Contains) {
            foreach ([...array_merge(...array_map(fn (Column $column): array => $column->searchColumns(), $table->columns)), ...$table->searchable] as $column) {
                if ($column instanceof ModelColumn) {
                    $advice[] = "{$this->at($column->name())} is searched in {$rows} rows or more, each of which a search reads: choose a searchMode() that reads an index.";
                }
            }
        }
        if ($table->pagination === Pagination::Numbered && $table->countLimit === null) {
            $advice[] = "[{$name}] holds {$rows} rows or more, which each page of the list counts: countLimit() bounds the count, and simplePaginate() and cursorPaginate() skip it.";
        }

        return $advice;
    }

    /**
     * What the list opens in, as an index writes it. Null for an order that no index holds.
     *
     * @param  list<Sort>  $levels
     * @return list<string>|null
     */
    private function defaultOrder(array $levels): ?array
    {
        $engine = Dialect::engine($this->model->newQuery());
        $order = [];
        $direction = '';
        foreach ($levels as $level) {
            if (! $level->column instanceof ModelColumn) {
                return null;
            }
            $name = $level->column->name();
            if (Dialect::placesNulls($this->model, $name, $level->direction)) {
                if ($engine === 'mariadb') {
                    return null;
                }
                $order["{$name} is null"] ??= "({$name} is null)";
            }
            $direction = $level->direction === SortDirection::Descending ? ' desc' : '';
            $order[$name] ??= $name.($engine === 'sqlite' && TableColumns::isText($this->model, $name) ? ' collate nocase' : '').$direction;
        }
        $key = $this->model->getKeyName();

        return array_values($order + [$key => $key.$direction]);
    }

    /**
     * The key of the tenant or the parent that each of the resource's records belongs to.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  class-string<Model>|null  $tenants
     */
    public static function ownerKey(Resource $resource, Model $model, ?string $tenants): ?string
    {
        $parent = $resource->parentLink();
        if ($parent !== null) {
            return $parent->getForeignKeyName();
        }
        $name = $resource->isScopedToTenant() ? $resource->resolveTenantOwnershipRelationship()?->name() : null;
        $tenant = $name === null ? null : $model->{$name}();

        // One that belongs to a tenant through a parent is looked up by the parent.
        return $tenant instanceof BelongsTo && $tenant->getRelated()::class === $tenants ? $tenant->getForeignKeyName() : null;
    }

    private function at(string $column): string
    {
        return "[{$this->model->getTable()}.{$column}]";
    }
}
