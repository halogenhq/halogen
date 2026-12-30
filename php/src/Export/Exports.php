<?php

declare(strict_types=1);

namespace Halogen\Export;

use Closure;
use Generator;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Conditions;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Http\Catalog;
use Halogen\Http\LazyValues;
use Halogen\Http\ListQuery;
use Halogen\Http\ListRecords;
use Halogen\Http\ListTable;
use Halogen\Http\ListTables;
use Halogen\Http\RecordValues;
use Halogen\Http\ResourceAccess;
use Halogen\I18n\Translations;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Table\Column;
use Halogen\Table\Computed;
use Halogen\Transfers\TransferOptions;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Support\Arr;
use Illuminate\Support\LazyCollection;
use Illuminate\Validation\ValidationException;

/** @internal */
final readonly class Exports
{
    // Of records that a query reads at once.
    private const int CHUNK = 500;

    public function __construct(private ListTables $tables, private ResourceAccess $access, private RecordValues $values, private LazyValues $lazy) {}

    /** @throws ValidationException */
    public static function format(Exporter $exporter, Selection $asked): Format
    {
        return $exporter->format($asked->format) ?? throw ValidationException::withMessages(['format' => Catalog::current()->message('exports.format.unknown')]);
    }

    /**
     * Whether the list reads the whole query that the page shows it by. Without a part of it, the file would hold more.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function isStale(Resource $resource, Selection $asked): bool
    {
        return $asked->keys === null && ! ListQuery::readsWhole(self::request($resource, $asked), $this->tables->of($resource));
    }

    /**
     * The keys of the records, in the list's order, which one query reads as they are taken.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return LazyCollection<int, int|string>
     */
    public function keys(Resource $resource, Selection $asked, ?int $limit = null): LazyCollection
    {
        return Translations::ofList($asked->query, fn (): LazyCollection => $this->ordered($resource, $asked, $limit));
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return LazyCollection<int, int|string>
     */
    private function ordered(Resource $resource, Selection $asked, ?int $limit): LazyCollection
    {
        $table = $this->tables->of($resource);
        $list = $this->asked($resource, $table, $asked);
        $sorts = array_merge([], ...array_map(fn ($level): array => $table->sortOf($level->name, $list->locale), $list->sort));
        $query = $this->matching($resource, $table, $list, $asked);
        ListRecords::load($resource, $query, array_filter($sorts, fn ($column): bool => $column instanceof Aggregate));
        ListRecords::sorted($resource, $query, $table, $list);
        if ($limit !== null) {
            $query->limit($limit);
        }

        $name = $query->getModel()->getKeyName();
        $rows = $query->toBase();
        // The aggregates that the order reads stay selected.
        $rows->columns ??= [$query->getModel()->getQualifiedKeyName()];

        /** @var LazyCollection<int, int|string> */
        return $rows->cursor()->map(fn (object $row): mixed => $row->{$name});
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function count(Resource $resource, Selection $asked): int
    {
        return Translations::ofList($asked->query, function () use ($resource, $asked): int {
            $table = $this->tables->of($resource);

            return $this->matching($resource, $table, $this->asked($resource, $table, $asked), $asked)->toBase()->getCountForPagination();
        });
    }

    /**
     * The rows of the records in the keys' order. One that left the list since its key was read is left out.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<int|string>  $keys
     * @return Generator<int, list<Cell>>
     */
    public function rows(Resource $resource, Exporter $exporter, Sheet $sheet, Selection $asked, array $keys, string $timezone): Generator
    {
        $read = Translations::ofList($asked->query, fn (): Closure => $this->reader($resource, $exporter, $sheet, $asked, $timezone));
        foreach (array_chunk($keys, self::CHUNK) as $chunk) {
            foreach (Translations::ofList($asked->query, fn (): array => $read($chunk)) as $cells) {
                yield $cells;
            }
        }
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return Closure(list<int|string>): list<list<Cell>>
     */
    private function reader(Resource $resource, Exporter $exporter, Sheet $sheet, Selection $asked, string $timezone): Closure
    {
        $table = $this->tables->of($resource);
        $matching = $this->matching($resource, $table, $this->asked($resource, $table, $asked), $asked);
        $sources = [];
        foreach ($sheet->columns as $column) {
            $sources[$column->name] = $column->translated() === null ? $column->source() : null;
        }
        /** @var array<string, ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate|Computed> $sources */
        $sources = array_filter($sources);
        ListRecords::load($resource, $matching, $sources);
        $loaded = array_filter(array_combine($sheet->names(), array_map(fn (SheetColumn $column): ?Column => $column->loaded(), $sheet->columns)));
        $options = TransferOptions::input($exporter->options, $asked->options);
        $translations = Translations::current();
        $text = new CellText($timezone, $options);

        return function (array $chunk) use ($resource, $matching, $sheet, $sources, $loaded, $options, $translations, $text): array {
            $rows = [];
            $records = (clone $matching)->whereKey($chunk)->get();
            if ($resource instanceof ManagedResource) {
                $resource->loadJoinRows(array_values($records->all()));
            }
            $keyed = array_map(fn (Model $record): string => self::key($record->getKey()), array_values($records->all()));
            $byKey = array_combine($keyed, $records->all());
            $batched = array_map(fn (Column $column): array => array_combine($keyed, $this->lazy->loaded($column, array_values($records->all()))), $loaded);
            foreach ($chunk as $key) {
                $record = $byKey[self::key($key)] ?? null;
                if ($record === null) {
                    continue;
                }
                $values = [...$this->values->read($record, $sources), ...array_map(fn (array $ofRecords): mixed => $ofRecords[self::key($key)] ?? null, $batched)];
                $rows[] = array_map(fn (SheetColumn $column): Cell => match (true) {
                    $column->shown !== null && ! $this->shows($resource, $column->shown, $record) => new Cell(''),
                    $column->translated() !== null => $text->of($column, $translations->in($record, $column->translated(), (string) $column->locale)),
                    $column->own?->state !== null => $text->of($column, $this->values->computed(($column->own->state)($record, $options)), $column->currencyOf($record)),
                    default => $text->of($column, $values[$column->name] ?? null, $column->currencyOf($record)),
                }, $sheet->columns);
            }

            return $rows;
        };
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function shows(Resource $resource, Column $column, Model $record): bool
    {
        return ! $this->access->decidesByRecord($resource, $column) || $this->access->shows($resource, $column, $record);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return Builder<Model>
     */
    private function matching(Resource $resource, ListTable $table, ListQuery $list, Selection $asked): Builder
    {
        $query = ListRecords::matching($resource, ListRecords::listed($resource, $table, $list), $table, $list);
        $name = $query->getModel()->getRouteKeyName();
        $isKey = fn (string $key): bool => Conditions::takesKey($query->getModel(), $name, $key);
        if ($asked->keys !== null) {
            $query->whereIn($query->qualifyColumn($name), array_filter($asked->keys, $isKey));
        }

        return $asked->except === [] ? $query : $query->whereNotIn($query->qualifyColumn($name), array_filter($asked->except, $isKey));
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function asked(Resource $resource, ListTable $table, Selection $asked): ListQuery
    {
        return ListQuery::read(self::request($resource, $asked), $table);
    }

    /**
     * The page's own query string, which the request of an export sends in its body. A page that shows several lists keeps
     * the state of each under its name.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private static function request(Resource $resource, Selection $asked): Request
    {
        $page = Request::create("/?{$asked->query}");

        return $resource instanceof ManagedResource
            ? Request::create('/?'.Arr::query([...Arr::wrap($page->query->all()[$resource->registered->name] ?? []), ...Arr::only($page->query->all(), 'locale')]))
            : $page;
    }

    private static function key(mixed $key): string
    {
        return is_scalar($key) ? (string) $key : '';
    }
}
