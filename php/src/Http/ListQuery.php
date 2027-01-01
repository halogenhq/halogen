<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\RelatedColumn;
use Halogen\I18n\Timezone;
use Halogen\I18n\Translations;
use Halogen\Schema\Absent;
use Halogen\Schema\CalendarView;
use Halogen\Schema\FilterValue;
use Halogen\Schema\ListLayout;
use Halogen\Schema\Map;
use Halogen\Schema\PlannerView;
use Halogen\Schema\SearchMode;
use Halogen\Schema\SelectFilter;
use Halogen\Schema\SortLevel;
use Halogen\Schema\TableQuery;
use Halogen\Schema\TernaryFilter;
use Halogen\Schema\TrashedFilter;
use Halogen\Support\Offered;
use Halogen\Table\Column;
use Halogen\Table\FieldsFilter;
use Halogen\Table\Filter;
use Halogen\Table\Group;
use Halogen\Table\Tab;
use Halogen\Table\ValueFilter;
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

    private const array OF_PROGRAM = ['cursor', 'group', 'lens', 'locale', 'page', 'per_page', 'search', 'sort', 'summaries', 'tab'];

    // As deep as five levels of a query builder's rules nest.
    private const int MAX_DEPTH = 16;

    private const int MAX_FIELDS = 1000;

    /**
     * @param  array<string, string|list<string>>  $filters
     * @param  list<SortLevel>  $sort
     * @param  array<string, string>  $searchColumns
     * @param  array<string, array<mixed>>  $fields  The filters by an object of values.
     * @param  ListLayout|null  $layout  What the list shows in place of its rows.
     * @param  bool  $isByRelevance  Whether the most relevant records to the search come first.
     * @param  int|null  $total  How many records another page of the list counted.
     * @param  array<int>  $limits  How many records each column of the board shows, by its value.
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
        public ?string $locale,
        public ?SortLevel $group = null,
        public array $searchColumns = [],
        public array $fields = [],
        public ?ListLayout $layout = null,
        public ?CalendarView $calendar = null,
        public ?PlannerView $planner = null,
        public ?string $date = null,
        public array $limits = [],
        public ?int $total = null,
        public bool $isByRelevance = false,
    ) {}

    /**
     * @param  string|null  $namespace  What the query string keeps the table's state under, as in `posts[page]`, on a page that shows others too.
     * @param  array<string, mixed>  $opens  What it asks where it asks for nothing of the kind.
     * @param  ListLayout|null  $shows  The layout that a widget shows its records in. Otherwise the layouts are the page's own list's.
     */
    public static function read(Request $request, ListTable $table, ?string $namespace = null, array $opens = [], ?ListLayout $shows = null): self
    {
        $asked = $namespace === null ? $request->query->all() : Arr::wrap($request->query->all()[$namespace] ?? []);
        $asked += $opens;
        $perPage = self::whole($asked['per_page'] ?? null);

        $isByCursor = $table->declared->pagination->isByCursor();
        $layout = self::layout($table, $namespace === null ? $asked['layout'] ?? null : $shows?->value);
        $search = $table->searched === [] ? null : self::text(mb_substr(self::text($asked['search'] ?? null) ?? '', 0, self::MAX_SEARCH));
        $group = match (true) {
            $layout !== null => null,
            array_key_exists('group', $asked) => self::group($table, self::text($asked['group'])),
            default => $table->defaultGroup(),
        };
        $sort = self::sort($table, self::text($asked['sort'] ?? null) ?? '');
        $isByRelevance = $table->searchMode === SearchMode::FullText && $search !== null && $group === null && $sort === [];
        $sort = $sort === [] && ! $isByRelevance ? $table->defaultSort() : $sort;
        $order = $request->path()."?{$namespace}?".implode(',', array_map(fn (?SortLevel $level): string => $level === null ? '' : ($level->descending ? '-' : '').$level->name, [$group, ...$sort]));
        // The tables of a page share its language.
        $locale = $table->isTranslatable() ? Translations::current()->shown($request->query->all()['locale'] ?? '') : null;
        $order .= $locale === null ? '' : "@{$locale}";
        $sealed = $isByCursor ? self::text($asked['cursor'] ?? null) : null;
        $cursor = $sealed === null ? null : self::open($sealed, $order);

        return new self(
            page: $isByCursor || $layout !== null ? null : self::whole($asked['page'] ?? null),
            perPage: $perPage === null || in_array($perPage, $table->declared->pageSizes(), true) ? $perPage : $table->declared->defaultPageSize(),
            search: $search,
            filters: self::filters($table, $asked),
            sort: $sort,
            tab: $table->tab(self::text($asked['tab'] ?? null)),
            cursor: $cursor,
            sealed: $cursor === null ? null : $sealed,
            order: $order,
            locale: $locale,
            group: $group,
            searchColumns: self::searchColumns($table, $asked['search_columns'] ?? null),
            fields: self::fields($table, $asked['filter'] ?? null),
            layout: $layout,
            calendar: $layout === ListLayout::Calendar ? CalendarView::tryFrom(self::text($asked['calendar'] ?? null) ?? '') ?? CalendarView::tryFrom(self::text($opens['calendar'] ?? null) ?? '') ?? $table->calendar?->view() : null,
            planner: $layout === ListLayout::Planner ? $table->planner?->viewOf(PlannerView::tryFrom(self::text($asked['planner'] ?? null) ?? '') ?? PlannerView::tryFrom(self::text($opens['planner'] ?? null) ?? '')) : null,
            date: $layout === ListLayout::Calendar || $layout === ListLayout::Planner ? self::day($asked['date'] ?? null) : null,
            limits: $layout === ListLayout::Board ? self::limits($asked['limits'] ?? null) : [],
            total: self::whole($asked['total'] ?? null),
            isByRelevance: $isByRelevance,
        );
    }

    /**
     * What a program asks of a list. No default applies, and it hears of each part that the list doesn't offer it.
     *
     * @param  array<string, mixed>  $asked  With the filters as `filter` and the rest as a page's URL has it.
     * @param  string  $list  What the cursor is for, beside its order.
     * @param  list<string>  $lenses  The names of those that the resource has.
     *
     * @throws ValidationException Under the name of each part, a filter's as `filters.status`.
     */
    public static function ofProgram(array $asked, ListTable $table, string $list, array $lenses = []): self
    {
        $refused = [];
        $filters = [];
        $values = $asked['filter'] ?? [];
        foreach (is_array($values) ? $values : [] as $name => $value) {
            $value = self::written($value);
            $filter = array_find($table->filters, fn (Filter $filter): bool => $filter->name === (string) $name);
            if ($filter === null) {
                $refused["filters.{$name}"] = "`{$name}` isn't a filter of these records.".Offered::names('filters', array_map(fn (Filter $filter): string => $filter->name, $table->filters));
            } elseif (! self::readsFilter($table, $filter->name, $value)) {
                $refused["filters.{$name}"] = "The filter `{$name}` doesn't take this value.".Offered::values(self::choices($filter));
            } elseif ($filter instanceof ValueFilter) {
                $filters[$filter->name] = self::filter($filter, $value);
            }
        }
        $wantedTab = self::text($asked['tab'] ?? null);
        $tab = $wantedTab === null ? null : array_find($table->tabs, fn (Tab $tab): bool => $tab->name === $wantedTab);
        $lens = self::text($asked['lens'] ?? null);
        $search = self::text($asked['search'] ?? null);
        $sort = self::text($asked['sort'] ?? null);
        $wantedGroup = self::text($asked['group'] ?? null);
        $group = self::group($table, $wantedGroup);
        $levels = self::sort($table, $sort ?? '', $refused);
        $isByRelevance = $table->searchMode === SearchMode::FullText && $search !== null && $group === null && $levels === [];
        $levels = $levels === [] && ! $isByRelevance ? $table->defaultSort() : $levels;
        $isByCursor = $table->declared->pagination->isByCursor();
        $order = "{$list}?".implode(',', array_map(fn (?SortLevel $level): string => $level === null ? '' : ($level->descending ? '-' : '').$level->name, [$group, ...$levels]));
        $locale = $table->isTranslatable() ? Translations::current()->shown() : null;
        $order .= $locale === null ? '' : "@{$locale}";
        $sealed = $isByCursor ? self::text($asked['cursor'] ?? null) : null;
        $cursor = $sealed === null ? null : self::open($sealed, $order);
        $refused += array_filter([
            'filters' => is_array($values) ? null : 'The filters are an object of values by name.',
            'tab' => $wantedTab !== null && $tab === null && $lens === null ? "These records' list has no tab `{$wantedTab}`.".Offered::names('tabs', array_map(fn (Tab $tab): string => $tab->name, $table->tabs)) : null,
            'lens' => match (true) {
                $lens === null => null,
                $wantedTab !== null => 'A list takes a `tab` or a `lens`, not both.',
                default => "These records have no lens `{$lens}`.".Offered::names('lenses', $lenses),
            },
            'search' => match (true) {
                $search === null => null,
                $table->searched === [] => "These records can't be searched.",
                mb_strlen($search) > self::MAX_SEARCH => 'A search has at most '.self::MAX_SEARCH.' characters.',
                default => null,
            },
            'group' => $wantedGroup !== null && $group === null ? "These records can't be grouped by `{$wantedGroup}`.".Offered::names('groups', array_map(fn (Group $group): string => $group->name(), $table->groups)) : null,
            'cursor' => $sealed !== null && $cursor === null ? 'The cursor reads on another list, or in another order.' : null,
        ], is_string(...));
        if ($refused !== []) {
            throw ValidationException::withMessages($refused);
        }

        /** @var array<string, string|list<string>> $filters */
        return new self(
            page: $isByCursor ? null : self::whole($asked['page'] ?? null),
            perPage: min(self::MAX_OF_PROGRAM, self::whole($asked['per_page'] ?? null) ?? $table->declared->defaultPageSize()),
            search: $search,
            filters: $filters,
            sort: $levels,
            tab: $tab,
            cursor: $cursor,
            sealed: $cursor === null ? null : $sealed,
            order: $order,
            locale: $locale,
            group: $group,
            fields: self::fields($table, $values),
            isByRelevance: $isByRelevance,
        );
    }

    /** @return list<string> The names of the columns that sort the list. */
    private static function sorts(ListTable $table): array
    {
        $names = array_map(fn (Column $column): string => $column->name(), $table->columns);

        return array_values(array_filter($names, fn (string $name): bool => $table->sortOf($name) !== []));
    }

    /** @return list<string> Every value that the filter takes, or none for one that takes others. */
    private static function choices(Filter $filter): array
    {
        $shown = $filter->toSchema();

        return match (true) {
            $shown instanceof TernaryFilter, $shown instanceof TrashedFilter => ['true', 'false'],
            ! $shown instanceof SelectFilter || $shown->options instanceof Absent || $filter->column instanceof RelatedColumn => [],
            default => [...array_map(strval(...), array_keys($shown->options->entries)), ...($shown->emptyOption === true ? ['__empty'] : [])],
        };
    }

    /**
     * A list that dropped a parameter would answer with more records than the program asked for.
     *
     * @param  array<array-key, mixed>  $asked  A program's query string.
     *
     * @throws ValidationException Under the name of each parameter that no list has.
     */
    public static function refuseUnknown(array $asked): void
    {
        $refused = [];
        foreach ($asked as $name => $value) {
            if ($name !== 'filter' && (is_array($value) || ! in_array($name, self::OF_PROGRAM, true))) {
                $name = is_array($value) ? "{$name}[]" : (string) $name;
                $refused[$name] = "These records' list has no parameter `{$name}`.";
            }
        }
        if ($refused !== []) {
            ksort($refused);
            throw ValidationException::withMessages($refused);
        }
    }

    /** A filter's value in JSON, as a URL would have it. */
    public static function written(mixed $value): mixed
    {
        return match (true) {
            is_bool($value) => $value ? 'true' : 'false',
            is_int($value), is_float($value) => (string) $value,
            is_array($value) => array_map(self::written(...), $value),
            default => $value,
        };
    }

    /** The first page alone. */
    public function first(): self
    {
        return new self(null, $this->perPage, $this->search, $this->filters, $this->sort, $this->tab, null, null, $this->order, $this->locale, $this->group, $this->searchColumns, $this->fields, $this->layout, $this->calendar, $this->planner, $this->date, $this->limits, isByRelevance: $this->isByRelevance);
    }

    /** What the server reads for the list's page: the browser searches the records of a client-side table itself. */
    public function ofPage(ListTable $table): self
    {
        return ! $table->declared->isClientSide ? $this : new self($this->page, $this->perPage, null, $this->filters, $this->sort, $this->tab, $this->cursor, $this->sealed, $this->order, $this->locale, $this->group, [], $this->fields, $this->layout, $this->calendar, $this->planner, $this->date, $this->limits, total: $this->total);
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
        $searches = $asked['search_columns'] ?? [];

        return self::isParsed($request->server->getString('QUERY_STRING'))
            && ($search === null || $table->searched !== [] && mb_strlen($search) <= self::MAX_SEARCH)
            && ($tab === null || array_any($table->tabs, fn (Tab $one): bool => $one->name === $tab))
            && (! self::holdsText($asked['layout'] ?? null) || self::layout($table, $asked['layout']) !== null)
            && (! self::holdsText($asked['calendar'] ?? null) || CalendarView::tryFrom(self::text($asked['calendar']) ?? '') !== null)
            && (! self::holdsText($asked['planner'] ?? null) || PlannerView::tryFrom(self::text($asked['planner']) ?? '') !== null)
            && (! self::holdsText($asked['date'] ?? null) || self::text($asked['date']) === self::day($asked['date']))
            && is_array($searches)
            && array_all($searches, fn (mixed $value, int|string $name): bool => ! self::holdsText($value) || is_string($value) && mb_strlen($value) <= self::MAX_SEARCH && $table->searchedAlone((string) $name) !== [])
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
        if ($filter instanceof FieldsFilter) {
            $read = is_array($value) && self::isBounded($value) ? $filter->read(self::cleaned($value)) : null;

            return $read !== null && count(Arr::flatten($read)) === count(Arr::flatten(self::cleaned((array) $value)));
        }
        $read = $filter instanceof ValueFilter ? self::filter($filter, $value) : null;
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

    /** Whether it asks for every record in the table's own order. */
    public function isUntouched(ListTable $table): bool
    {
        return $this->search === null && $this->searchColumns === [] && $this->filters === [] && $this->fields === []
            && $this->tab === null && $this->group === null && $this->layout === null && $this->sort == $table->defaultSort();
    }

    public function toSchema(): TableQuery
    {
        return new TableQuery(
            cursor: $this->sealed,
            filters: new Map([...array_map(fn (string|array $value): FilterValue => new FilterValue($value), $this->filters), ...array_map(self::value(...), $this->fields)]),
            group: $this->group,
            page: $this->page,
            perPage: $this->perPage,
            search: $this->search,
            searchColumns: new Map($this->searchColumns),
            sort: $this->sort,
            tab: $this->tab?->name,
            calendar: $this->calendar ?? Absent::Property,
            date: $this->date ?? Absent::Property,
            layout: $this->layout ?? Absent::Property,
            limits: $this->limits === [] ? Absent::Property : new Map($this->limits),
            locale: $this->locale ?? Absent::Property,
            planner: $this->planner ?? Absent::Property,
        );
    }

    private static function layout(ListTable $table, mixed $asked): ?ListLayout
    {
        return match ($layout = ListLayout::tryFrom(self::text($asked) ?? '')) {
            ListLayout::Board => $table->board === null ? null : $layout,
            ListLayout::Calendar => $table->calendar === null ? null : $layout,
            ListLayout::Planner => $table->planner === null ? null : $layout,
            default => null,
        };
    }

    /** The date, or today in the user's time zone for text that is none. */
    private static function day(mixed $asked): string
    {
        $isDay = preg_match('/^(\d{4})-(\d{2})-(\d{2})$/D', self::text($asked) ?? '', $found) === 1 && (int) $found[1] > 0 && checkdate((int) $found[2], (int) $found[3], (int) $found[1]);

        return $isDay ? $found[0] : now(Timezone::current())->format('Y-m-d');
    }

    /** @return array<int> */
    private static function limits(mixed $asked): array
    {
        return array_filter(array_map(self::whole(...), is_array($asked) ? $asked : []), is_int(...));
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
            if (! $filter instanceof ValueFilter) {
                continue;
            }
            $value = $isAsked ? self::filter($filter, $values[$filter->name] ?? null) : $filter->initial();
            if ($value !== null) {
                $filters[$filter->name] = $value;
            }
        }

        return $filters;
    }

    /**
     * What a query string sets of the list's state that a view keeps, without its page: no part that the table lacks, and none
     * that it leaves to the table's defaults.
     */
    public static function kept(ListTable $table, string $query): string
    {
        // PHP warns of the pairs past its limit.
        parse_str(implode('&', array_slice(explode('&', $query), 0, (int) ini_get('max_input_vars'))), $asked);
        $read = self::read(Request::create('/', parameters: $asked), $table);
        $levels = fn (SortLevel ...$levels): string => implode(',', array_map(fn (SortLevel $level): string => ($level->descending ? '-' : '').$level->name, $levels));
        $sorts = array_filter(explode(',', self::text($asked['sort'] ?? null) ?? ''), fn (string $level): bool => $table->sortOf(ltrim(trim($level), '-')) !== []);
        $group = self::text($asked['group'] ?? null);
        $filters = self::pairs('filter', [...$read->filters, ...$read->fields]);
        $pairs = [
            ...($read->search === null ? [] : [['search', $read->search]]),
            ...self::pairs('search_columns', $read->searchColumns),
            ...($sorts === [] ? [] : [['sort', $levels(...$read->sort)]]),
            ...(array_key_exists('group', $asked) && ($group === null || $read->group !== null) ? [['group', $read->group === null ? '' : $levels($read->group)]] : []),
            ...($read->layout === null ? [] : [['layout', $read->layout->value]]),
            ...($read->calendar === null || $read->calendar === $table->calendar?->view() ? [] : [['calendar', $read->calendar->value]]),
            ...($read->planner === null || $read->planner === $table->planner?->viewOf(null) ? [] : [['planner', $read->planner->value]]),
            ...($read->perPage === null ? [] : [['per_page', (string) $read->perPage]]),
            ...($read->tab === null || $read->tab->name !== self::text($asked['tab'] ?? null) ? [] : [['tab', $read->tab->name]]),
            ...(array_key_exists('filter', $asked) ? ($filters === [] ? [['filter[]', '']] : $filters) : []),
        ];

        return implode('&', array_map(fn (array $pair): string => urlencode($pair[0]).'='.urlencode($pair[1]), $pairs));
    }

    /**
     * @param  array<mixed>  $values
     * @return list<array{string, string}>
     */
    private static function pairs(string $prefix, array $values): array
    {
        $isList = array_is_list($values) && ! array_any($values, fn (mixed $one): bool => is_array($one));
        $pairs = [];
        foreach ($values as $key => $value) {
            $name = $isList ? "{$prefix}[]" : "{$prefix}[{$key}]";
            array_push($pairs, ...is_array($value) ? self::pairs($name, $value) : (is_string($value) ? [[$name, $value]] : []));
        }

        return $pairs;
    }

    /** @return string|list<string>|null */
    private static function filter(ValueFilter $filter, mixed $value): string|array|null
    {
        $asked = is_array($value) && array_is_list($value)
            ? array_values(array_filter(array_map(self::text(...), $value), is_string(...)))
            : self::text($value);

        return $asked === null || $asked === [] ? null : $filter->read($asked);
    }

    /** @return array<string, array<mixed>> */
    private static function fields(ListTable $table, mixed $asked): array
    {
        $fields = [];
        foreach ($table->filters as $filter) {
            $value = is_array($asked) ? $asked[$filter->name] ?? null : null;
            $read = $filter instanceof FieldsFilter && is_array($value) && self::isBounded($value) ? $filter->read(self::cleaned($value)) : null;
            if ($read !== null) {
                $fields[$filter->name] = $read;
            }
        }

        return $fields;
    }

    /** @param array<mixed> $value */
    private static function isBounded(array $value, int $depth = 1): bool
    {
        return $depth <= self::MAX_DEPTH && count($value, COUNT_RECURSIVE) <= self::MAX_FIELDS && array_all($value, fn (mixed $one): bool => ! is_array($one) || self::isBounded($one, $depth + 1));
    }

    /**
     * Without the texts that are empty.
     *
     * @param  array<mixed>  $value
     * @return array<mixed>
     */
    private static function cleaned(array $value): array
    {
        $isList = array_is_list($value) && ! array_any($value, fn (mixed $one): bool => is_array($one));
        $value = array_filter(array_map(fn (mixed $one): string|array|null => is_array($one) ? self::cleaned($one) : self::text($one), $value), fn (string|array|null $one): bool => $one !== null && $one !== []);

        return $isList ? array_values($value) : $value;
    }

    private static function value(mixed $value): FilterValue
    {
        return new FilterValue(match (true) {
            ! is_array($value) => is_string($value) ? $value : '',
            array_is_list($value) && ! array_any($value, fn (mixed $one): bool => is_array($one)) => array_values(array_filter($value, is_string(...))),
            default => new Map(array_map(self::value(...), $value)),
        });
    }

    /** @return array<string, string> */
    private static function searchColumns(ListTable $table, mixed $asked): array
    {
        $searches = [];
        foreach (is_array($asked) ? $asked : [] as $name => $value) {
            $search = self::text(mb_substr(self::text($value) ?? '', 0, self::MAX_SEARCH));
            if ($search !== null && $table->searchedAlone((string) $name) !== []) {
                $searches[(string) $name] = $search;
            }
        }

        return $searches;
    }

    private static function group(ListTable $table, ?string $asked): ?SortLevel
    {
        $name = ltrim((string) $asked, '-');

        return $table->group($name) === null ? null : new SortLevel(str_starts_with((string) $asked, '-'), $name);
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
                $refused['sort'] ??= "These records can't be sorted by `{$name}`.".Offered::names('sorts', self::sorts($table));
            }
        }

        return array_slice(array_values($levels), 0, self::MAX_SORTS);
    }

    public static function whole(mixed $value): ?int
    {
        $whole = filter_var($value, FILTER_VALIDATE_INT, ['options' => ['min_range' => 1]]);

        return $whole === false ? null : $whole;
    }
}
