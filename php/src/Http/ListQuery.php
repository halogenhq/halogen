<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Schema\FilterValue;
use Halogen\Schema\Map;
use Halogen\Schema\SortLevel;
use Halogen\Schema\TableQuery;
use Halogen\Table\Filter;
use Illuminate\Http\Request;

/**
 * What a query string asks of a list, without what the user's table doesn't offer.
 *
 * @internal
 */
final readonly class ListQuery
{
    private const int MAX_SEARCH = 1000;

    private const int MAX_SORTS = 5;

    /**
     * @param  array<string, string|list<string>>  $filters
     * @param  list<SortLevel>  $sort
     */
    private function __construct(
        public ?int $page,
        public ?int $perPage,
        public ?string $search,
        public array $filters,
        public array $sort,
    ) {}

    public static function read(Request $request, ListTable $table): self
    {
        $asked = $request->query->all();
        $perPage = self::whole($asked['per_page'] ?? null);

        return new self(
            page: self::whole($asked['page'] ?? null),
            perPage: $perPage === null || in_array($perPage, RecordList::PER_PAGE, true) ? $perPage : RecordList::PER_PAGE[0],
            search: $table->searched() === [] ? null : self::text(mb_substr(self::text($asked['search'] ?? null) ?? '', 0, self::MAX_SEARCH)),
            filters: self::filters($table, $asked),
            sort: self::sort($table, self::text($asked['sort'] ?? null) ?? ''),
        );
    }

    public function toSchema(): TableQuery
    {
        return new TableQuery(
            cursor: null,
            filters: new Map(array_map(fn (string|array $value): FilterValue => new FilterValue($value), $this->filters)),
            group: null,
            page: $this->page,
            perPage: $this->perPage,
            search: $this->search,
            searchColumns: new Map,
            sort: $this->sort,
            tab: null,
        );
    }

    /** Without the bytes that a database refuses. */
    public static function text(mixed $value): ?string
    {
        $text = is_string($value) ? trim(str_replace("\0", '', mb_scrub($value))) : '';

        return $text === '' ? null : $text;
    }

    /**
     * @param  array<mixed>  $asked
     * @return array<string, string|list<string>>
     */
    private static function filters(ListTable $table, array $asked): array
    {
        // Any filter, `filter[]=` too, stands in for the defaults of all of them.
        $isAsked = array_key_exists('filter', $asked);
        $values = is_array($asked['filter'] ?? null) ? $asked['filter'] : [];
        $filters = [];
        foreach ($table->filters as $filter) {
            $value = $isAsked ? self::filter($filter, $values[$filter->name] ?? null) : $filter->initial();
            if ($value !== null) {
                $filters[$filter->name] = $value;
            }
        }

        return $filters;
    }

    /** @return string|list<string>|null */
    private static function filter(Filter $filter, mixed $value): string|array|null
    {
        $asked = is_array($value) && array_is_list($value)
            ? array_values(array_filter(array_map(self::text(...), $value), is_string(...)))
            : self::text($value);

        return $asked === null || $asked === [] ? null : $filter->read($asked);
    }

    /** @return list<SortLevel> */
    private static function sort(ListTable $table, string $asked): array
    {
        $levels = [];
        foreach (explode(',', $asked) as $level) {
            $level = trim($level);
            $name = ltrim($level, '-');
            if ($table->sortOf($name) !== null) {
                $levels[$name] ??= new SortLevel(str_starts_with($level, '-'), $name);
            }
        }
        $levels = array_slice(array_values($levels), 0, self::MAX_SORTS);

        return $levels === [] && $table->defaultSort !== null ? [$table->defaultSort] : $levels;
    }

    public static function whole(mixed $value): ?int
    {
        $whole = filter_var($value, FILTER_VALIDATE_INT, ['options' => ['min_range' => 1]]);

        return $whole === false ? null : $whole;
    }
}
