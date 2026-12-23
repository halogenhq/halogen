<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Schema\FilterValue;
use Halogen\Schema\Map;
use Halogen\Schema\SortLevel;
use Halogen\Schema\TableQuery;
use Halogen\Table\Filter;
use Halogen\Table\Pagination;
use Halogen\Table\Tab;
use Illuminate\Contracts\Encryption\DecryptException;
use Illuminate\Http\Request;
use Illuminate\Pagination\Cursor;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Crypt;
use Illuminate\Validation\ValidationException;

/**
 * What a query string asks of a list, without what the user's table doesn't offer.
 *
 * @internal
 */
final readonly class ListQuery
{
    private const int MAX_SEARCH = 1000;

    private const int MAX_SORTS = 5;

    private const int MAX_OF_PROGRAM = 50;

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
        public ?Tab $tab,
        public ?Cursor $cursor,
        private ?string $sealed,
        private string $order,
    ) {}

    /**
     * @param  string|null  $namespace  What the query string keeps the table's state under, as in `posts[page]`, on a page that shows others too.
     * @param  array<string, mixed>  $opens  What it asks where it asks for nothing of the kind.
     */
    public static function read(Request $request, ListTable $table, ?string $namespace = null, array $opens = []): self
    {
        $asked = $namespace === null ? $request->query->all() : Arr::wrap($request->query->all()[$namespace] ?? []);
        $asked += $opens;
        $perPage = self::whole($asked['per_page'] ?? null);

        $isByCursor = $table->declared->pagination === Pagination::Cursor;
        $sort = self::sort($table, self::text($asked['sort'] ?? null) ?? '');
        $order = $request->path()."?{$namespace}?".implode(',', array_map(fn (SortLevel $level): string => ($level->descending ? '-' : '').$level->name, $sort));
        $sealed = $isByCursor ? self::text($asked['cursor'] ?? null) : null;
        $cursor = $sealed === null ? null : self::open($sealed, $order);

        return new self(
            page: $isByCursor ? null : self::whole($asked['page'] ?? null),
            perPage: $perPage === null || in_array($perPage, $table->declared->pageSizes, true) ? $perPage : $table->declared->defaultPageSize(),
            search: $table->searched === [] ? null : self::text(mb_substr(self::text($asked['search'] ?? null) ?? '', 0, self::MAX_SEARCH)),
            filters: self::filters($table, $asked),
            sort: $sort,
            tab: $table->tab(self::text($asked['tab'] ?? null)),
            cursor: $cursor,
            sealed: $cursor === null ? null : $sealed,
            order: $order,
        );
    }

    /**
     * What a program asks of a list. No default applies, and it hears of each part that the list doesn't offer it.
     *
     * @param  array<string, mixed>  $asked  With the tab's name as `read`, the filters as `filter` and the rest as a page's URL has it.
     * @param  string  $list  What the cursor is for, beside its order.
     *
     * @throws ValidationException Under the name of each part, a filter's as `filters.status`.
     */
    public static function ofProgram(array $asked, ListTable $table, string $list): self
    {
        $refused = [];
        $filters = [];
        $values = $asked['filter'] ?? [];
        foreach (is_array($values) ? $values : [] as $name => $value) {
            $value = self::written($value);
            $filter = array_find($table->filters, fn (Filter $filter): bool => $filter->name === (string) $name);
            if ($filter === null) {
                $refused["filters.{$name}"] = "`{$name}` isn't a filter of these records.";
            } elseif (! self::readsFilter($table, $filter->name, $value)) {
                $refused["filters.{$name}"] = "The filter `{$name}` doesn't take this value.";
            } else {
                $filters[$filter->name] = self::filter($filter, $value);
            }
        }
        $read = self::text($asked['read'] ?? null);
        $tab = $read === null ? null : array_find($table->tabs, fn (Tab $tab): bool => $tab->name === $read);
        $search = self::text($asked['search'] ?? null);
        $sort = self::text($asked['sort'] ?? null);
        $levels = self::sort($table, $sort ?? '', $refused);
        $isByCursor = $table->declared->pagination === Pagination::Cursor;
        $order = "{$list}?".implode(',', array_map(fn (SortLevel $level): string => ($level->descending ? '-' : '').$level->name, $levels));
        $sealed = $isByCursor ? self::text($asked['cursor'] ?? null) : null;
        $cursor = $sealed === null ? null : self::open($sealed, $order);
        $refused += array_filter([
            'filters' => is_array($values) ? null : 'The filters are an object of values by name.',
            'read' => $read !== null && $tab === null ? "`{$read}` is neither a tab nor a lens of these records' list." : null,
            'search' => match (true) {
                $search === null => null,
                $table->searched === [] => "These records can't be searched.",
                mb_strlen($search) > self::MAX_SEARCH => 'A search has at most '.self::MAX_SEARCH.' characters.',
                default => null,
            },
            'group' => ($group = self::text($asked['group'] ?? null)) === null ? null : "These records can't be grouped by `{$group}`.",
            'cursor' => $sealed !== null && $cursor === null ? 'The cursor reads on another list, or in another order.' : null,
        ], is_string(...));
        if ($refused !== []) {
            throw ValidationException::withMessages($refused);
        }
        $wanted = min(self::MAX_OF_PROGRAM, self::whole($asked['per_page'] ?? null) ?? $table->declared->defaultPageSize());
        $sizes = array_filter($table->declared->pageSizes, fn (int $size): bool => $size <= $wanted);

        /** @var array<string, string|list<string>> $filters */
        return new self(
            page: $isByCursor ? null : self::whole($asked['page'] ?? null),
            perPage: $sizes === [] ? min($wanted, ...$table->declared->pageSizes) : max($sizes),
            search: $search,
            filters: $filters,
            sort: $levels,
            tab: $tab,
            cursor: $cursor,
            sealed: $cursor === null ? null : $sealed,
            order: $order,
        );
    }

    /** A filter's value in JSON, as a URL would have it. */
    private static function written(mixed $value): mixed
    {
        return match (true) {
            is_bool($value) => $value ? 'true' : 'false',
            is_int($value), is_float($value) => (string) $value,
            is_array($value) => array_map(self::written(...), $value),
            default => $value,
        };
    }

    /** The first page alone, of so many records. */
    public function first(?int $records): self
    {
        return new self(null, $records ?? $this->perPage, $this->search, $this->filters, $this->sort, $this->tab, null, null, $this->order);
    }

    /**
     * Whether the list reads all that the query string narrows it by. A run on every match would take more records than the
     * list shows without the part that `read()` leaves out.
     */
    public static function readsWhole(Request $request, ListTable $table): bool
    {
        $asked = $request->query->all();
        $search = self::text($asked['search'] ?? null);
        $tab = self::text($asked['tab'] ?? null);
        $filters = $asked['filter'] ?? [];

        return self::isParsed($request->server->getString('QUERY_STRING'))
            && ($search === null || $table->searched !== [] && mb_strlen($search) <= self::MAX_SEARCH)
            && ($tab === null || array_any($table->tabs, fn (Tab $one): bool => $one->name === $tab))
            // A list has no other layout, and no column that searches on its own.
            && ! self::holdsText($asked['layout'] ?? null)
            && ! self::holdsText($asked['search_columns'] ?? null)
            && is_array($filters)
            && array_all($filters, fn (mixed $value, int|string $name): bool => ! self::holdsText($value) || self::readsFilter($table, (string) $name, $value));
    }

    /** PHP drops the pairs past its limit, and writes the key of a bracket that doesn't close as another one. */
    private static function isParsed(string $query): bool
    {
        $pairs = explode('&', $query);

        return count($pairs) <= (int) ini_get('max_input_vars')
            && array_all($pairs, fn (string $pair): bool => preg_match('/^(filter|search_columns)\[(?![^\]]*\])/', urldecode($pair)) !== 1);
    }

    private static function holdsText(mixed $value): bool
    {
        return array_any(Arr::flatten([$value]), fn (mixed $one): bool => self::text($one) !== null);
    }

    private static function readsFilter(ListTable $table, string $name, mixed $value): bool
    {
        $filter = array_find($table->filters, fn (Filter $filter): bool => $filter->name === $name);
        $read = $filter === null ? null : self::filter($filter, $value);
        $values = array_unique(array_filter(array_map(self::text(...), Arr::flatten([$value])), is_string(...)));

        return $read !== null && count((array) $read) === count($values);
    }

    /**
     * A cursor holds the values of a row, which only the list and the order that it came from compare. One that the server
     * didn't write reads as the first page.
     */
    public function seal(?Cursor $cursor): ?string
    {
        return $cursor === null ? null : Crypt::encryptString("{$this->order}\n{$cursor->encode()}");
    }

    private static function open(string $sealed, string $order): ?Cursor
    {
        try {
            [$sealedFor, $cursor] = explode("\n", Crypt::decryptString($sealed), 2) + [1 => ''];
        } catch (DecryptException) {
            return null;
        }

        return $sealedFor === $order ? Cursor::fromEncoded($cursor) : null;
    }

    public function toSchema(): TableQuery
    {
        return new TableQuery(
            cursor: $this->sealed,
            filters: new Map(array_map(fn (string|array $value): FilterValue => new FilterValue($value), $this->filters)),
            group: null,
            page: $this->page,
            perPage: $this->perPage,
            search: $this->search,
            searchColumns: new Map,
            sort: $this->sort,
            tab: $this->tab?->name,
        );
    }

    /** Without the bytes that a database refuses. */
    public static function text(mixed $value): ?string
    {
        $text = is_string($value) ? trim(str_replace("\0", '', mb_scrub($value))) : '';

        return $text === '' ? null : $text;
    }

    /**
     * The keys whose labels a browser asks for.
     *
     * @param  array<mixed>  $values
     * @return list<string>
     */
    public static function texts(array $values): array
    {
        return array_slice(array_values(array_filter(array_map(self::text(...), $values), is_string(...))), 0, RelatedRecords::LIMIT);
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

    /**
     * @param  array<string, string>|null  $refused  Takes each name that the list doesn't sort by.
     * @return list<SortLevel>
     */
    private static function sort(ListTable $table, string $asked, ?array &$refused = null): array
    {
        $levels = [];
        foreach (explode(',', $asked) as $level) {
            $level = trim($level);
            $name = ltrim($level, '-');
            if ($table->sortOf($name) !== []) {
                $levels[$name] ??= new SortLevel(str_starts_with($level, '-'), $name);
            } elseif ($name !== '' && $refused !== null) {
                $refused['sort'] ??= "These records can't be sorted by `{$name}`.";
            }
        }
        $levels = array_slice(array_values($levels), 0, self::MAX_SORTS);

        return $levels === [] ? $table->defaultSort() : $levels;
    }

    public static function whole(mixed $value): ?int
    {
        $whole = filter_var($value, FILTER_VALIDATE_INT, ['options' => ['min_range' => 1]]);

        return $whole === false ? null : $whole;
    }
}
