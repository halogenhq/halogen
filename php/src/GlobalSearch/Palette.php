<?php

declare(strict_types=1);

namespace Halogen\GlobalSearch;

use Closure;
use Halogen\Action\BoundActions;
use Halogen\Action\KeyBinding;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Conditions;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Http\ActionStates;
use Halogen\Http\ListQuery;
use Halogen\Http\ListSearch;
use Halogen\Http\ListTable;
use Halogen\Http\ListTables;
use Halogen\Http\RecordValues;
use Halogen\Http\RelatedCells;
use Halogen\Http\ResourceAccess;
use Halogen\Http\SafeUrl;
use Halogen\Http\SearchRanking;
use Halogen\I18n\Words;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\GlobalSearch as Schema;
use Halogen\Schema\GlobalSearchResult;
use Halogen\Schema\GlobalSearchResultAction;
use Halogen\Schema\GlobalSearchResultDetail;
use Halogen\Schema\GlobalSearchResultGroup;
use Halogen\Schema\SearchMode;
use Halogen\Support\RecordKey;
use Halogen\Table\Tab;
use Halogen\Tenancy\Subscription;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Log;
use LogicException;
use ReflectionMethod;

/**
 * What the panel's search finds, as the user's lists would show it.
 *
 * @internal
 */
final readonly class Palette
{
    private const int MAX_SEARCH = 1_000;

    private const float SECONDS = 2.0;

    public function __construct(
        private PanelDefinition $panel,
        private PanelResources $resources,
        private ResourceAccess $access,
        private ListTables $tables,
        private RecordValues $values,
        private RelatedCells $urls,
        private ActionStates $states,
        private TenantOwnership $tenants,
        private Subscription $subscription,
        private Container $container,
    ) {}

    public function toSchema(): ?Schema
    {
        $settings = $this->panel->globalSearch;
        if ($settings->isDisabled || $settings->providers === [] && $this->searched() === []) {
            return null;
        }

        return new Schema($settings->debounce, implode(' ', array_map(fn (KeyBinding $key): string => $key->shortcut(), $settings->keyBindings)) ?: 'mod+k');
    }

    /** @return list<GlobalSearchResultGroup> Those with a result. */
    public function find(string $search, Authenticatable $user): array
    {
        $search = self::text($search);
        if ($search === '') {
            return [];
        }
        $sources = $this->sources($this->searched(), $search);
        foreach ($this->panel->globalSearch->providers as $class) {
            /** @var GlobalSearchProvider $provider */
            $provider = $this->container->make($class);
            $sources[$class] = fn (): GlobalSearchResultGroup => new GlobalSearchResultGroup($provider->label(), $this->safe($class, $provider->results($search, $user)), provider: $provider->id());
        }

        return self::found($this->timed($sources));
    }

    /**
     * What some of the resources find.
     *
     * @param  list<array{\Halogen\Resource<Model>, GlobalSearch}>  $searched
     * @return list<GlobalSearchResultGroup> Those with a result.
     */
    public function among(array $searched, string $search): array
    {
        $search = self::text($search);

        return $search === '' ? [] : self::found($this->timed($this->sources($searched, $search)));
    }

    /**
     * What each source finds, until they have taken too long together.
     *
     * @template TFound
     *
     * @param  array<string, Closure(): TFound>  $sources  By the name that the log gives it.
     * @return list<TFound>
     */
    public function timed(array $sources): array
    {
        $answers = [];
        $started = microtime(true);
        foreach ($sources as $name => $find) {
            // Someone waits for it as they type, so a slow source costs them the rest and not the whole answer.
            if (microtime(true) - $started > self::SECONDS) {
                Log::warning("The global search ran out of time before [{$name}].", ['panel' => $this->panel->id]);

                break;
            }
            $answers[] = $find();
        }

        return $answers;
    }

    private static function text(string $search): string
    {
        return trim(mb_substr(trim($search), 0, self::MAX_SEARCH));
    }

    /**
     * @param  list<array{\Halogen\Resource<Model>, GlobalSearch}>  $searched
     * @return array<string, Closure(): GlobalSearchResultGroup>
     */
    private function sources(array $searched, string $search): array
    {
        $sources = [];
        foreach ($searched as [$resource, $declared]) {
            $sources[$resource->slug()] = function () use ($resource, $declared, $search): GlobalSearchResultGroup {
                $records = $this->matches($resource, $declared, $search, $declared->limit + 1);

                return new GlobalSearchResultGroup(
                    Words::text($resource->navigationLabel()),
                    array_values(array_filter(array_map(fn (Model $record): ?GlobalSearchResult => $this->result($resource, $declared, $record), array_slice($records, 0, $declared->limit)))),
                    (count($records) > $declared->limit ? $this->allResultsUrl($resource, $declared, $search) : null) ?? Absent::Property,
                    resource: $resource->slug(),
                );
            };
        }

        return $sources;
    }

    /**
     * @param  list<GlobalSearchResultGroup>  $groups
     * @return list<GlobalSearchResultGroup>
     */
    private static function found(array $groups): array
    {
        return array_values(array_filter($groups, fn (GlobalSearchResultGroup $group): bool => $group->results !== []));
    }

    /** @return list<array{\Halogen\Resource<Model>, GlobalSearch}> In the order of their groups. */
    public function searched(): array
    {
        $searched = [];
        $all = $this->subscription->opened($this->resources->all());
        foreach ($all as $resource) {
            $declared = $resource->resolveGlobalSearch();
            // One that extends another and inherits its search would find the other's records a second time.
            $by = (new ReflectionMethod($resource, 'globalSearch'))->class;
            $isRepeated = $by !== $resource::class && array_any($all, fn (Resource $other): bool => $other::class !== $resource::class && $resource instanceof $other && is_a($other, $by));
            if ($declared !== null && ! $isRepeated) {
                $searched[] = [$resource, $declared];
            }
        }
        usort($searched, fn (array $one, array $other): int => $one[1]->sort <=> $other[1]->sort);

        return $searched;
    }

    /**
     * The records whose columns that the user sees hold the words, whichever of the records they may open.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<Model>
     */
    public function records(Resource $resource, GlobalSearch $declared, string $search): array
    {
        return $this->matches($resource, $declared, $search, $declared->limit);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<Model>
     */
    private function matches(Resource $resource, GlobalSearch $declared, string $search, int $limit): array
    {
        if (! $this->access->allows($resource, 'viewAny')) {
            return [];
        }
        // That a search finds a record tells what the column holds.
        $columns = ListTable::inLanguages($this->tables->open($resource, $declared->columns), $resource);
        $terms = $this->terms($declared, $search);
        if ($columns === [] || $terms === []) {
            return [];
        }
        $query = $resource->scopedQuery();
        if ($declared->query !== null) {
            // The tenant's condition comes last, past what the closure can loosen.
            $query = $this->tenants->scope($resource, Conditions::grouped(($declared->query)($query, $search)));
        }

        $inTrigrams = ListSearch::inTrigrams($resource->resolveTable());
        ListSearch::within($resource, $query, $columns, $terms, $inTrigrams);
        if ($declared->ranksResults) {
            SearchRanking::order($resource, $query, $columns, trim(str_replace('"', '', $search)), $inTrigrams);
        }

        return array_values($query->orderByDesc($query->getModel()->getQualifiedKeyName())->limit($limit)->get()->all());
    }

    /** @return list<string> */
    private function terms(GlobalSearch $declared, string $search): array
    {
        return $declared->splitsTerms ?? $this->panel->globalSearch->splitsTerms
            ? ListSearch::terms($search)
            : array_values(array_filter([trim(str_replace('"', '', $search))], fn (string $term): bool => $term !== ''));
    }

    /**
     * The list with the same search, or null for one that would find other records.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function allResultsUrl(Resource $resource, GlobalSearch $declared, string $search): ?string
    {
        if ($resource->parentResource() !== null) {
            return null;
        }
        $table = $this->tables->of($resource);
        $names = function (array $columns): array {
            /** @var list<Column<Model, mixed>|RelatedColumn<*, mixed>> $columns */
            $names = array_unique(array_map(fn (Column|RelatedColumn $column): string => $column instanceof RelatedColumn ? "{$column->relation()}.{$column->name()}" : $column->name(), $columns));
            sort($names);

            return $names;
        };
        if ($table->isSearchedUsing || $table->searchMode === SearchMode::Engine
            || $names($table->searched) !== $names($this->tables->open($resource, $declared->columns))
            || ListSearch::wordsOf($table->declared, $search) !== $this->terms($declared, $search)) {
            return null;
        }
        $opened = ListQuery::read(Request::create('/'), $table);
        $tab = $opened->tab === null || $opened->tab->keepsAll() ? null : array_find($table->tabs, fn (Tab $tab): bool => $tab->keepsAll());
        if ($tab === null && $opened->tab?->keepsAll() === false) {
            return null;
        }
        $query = array_filter([
            'filter[]' => $opened->filters === [] && $opened->fields === [] ? null : '',
            'search' => $search,
            'tab' => $tab?->name,
        ], is_string(...));

        return $this->resources->url($resource, 'index', isAbsolute: true).'?'.http_build_query($query);
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function result(Resource $resource, GlobalSearch $declared, Model $record): ?GlobalSearchResult
    {
        $page = $this->urls->page($resource, $record);
        $url = $declared->url !== null && ($page !== null || $resource->hasPages() && $this->access->reaches($resource, $record)) ? ($declared->url)($record) ?? $page : $page;
        if ($url === null) {
            return null;
        }
        $title = $resource->resolveRecordTitle();
        $details = $declared->details === null ? [] : ($declared->details)($record);
        $results = $this->safe($resource::class, [new GlobalSearchResult(
            $declared->title !== null ? ($declared->title)($record)
                : ($title === null || $this->tables->open($resource, [$title]) === [] ? null : $this->values->title($resource, $record))
                ?? Words::text($resource->modelLabel()).' '.RecordKey::of($record->getKey()),
            $url,
            $this->actions($resource, $declared, $record) ?: Absent::Property,
            array_map(fn (string $label, string $value): GlobalSearchResultDetail => new GlobalSearchResultDetail($label, $value), array_keys($details), $details) ?: Absent::Property,
        )]);

        return $results[0] ?? null;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<GlobalSearchResultAction>
     */
    private function actions(Resource $resource, GlobalSearch $declared, Model $record): array
    {
        $bound = BoundActions::of($declared->actions, $resource->model(), $this->container)->all();
        $states = $this->states->of($resource, $bound, $record);
        $actions = [];
        foreach ($bound as $action) {
            $url = ($states->entries[$action->name] ?? null)?->url;
            $link = $action->definition;
            if (is_string($url) && $link instanceof UrlAction) {
                $actions[] = new GlobalSearchResultAction($action->label(), $action->name, $url, $link->opensInNewTab ?: Absent::Property);
            }
        }

        return $actions;
    }

    /**
     * Those whose links the panel may open.
     *
     * @param  list<GlobalSearchResult>  $results
     * @return list<GlobalSearchResult>
     */
    private function safe(string $source, array $results): array
    {
        return array_values(array_filter($results, function (GlobalSearchResult $result) use ($source): bool {
            $actions = $result->actions instanceof Absent ? [] : $result->actions;
            $isSafe = SafeUrl::isSafe($result->url) && array_all($actions, fn (GlobalSearchResultAction $action): bool => SafeUrl::isSafe($action->url));
            if (! $isSafe) {
                report(new LogicException("The global search of {$source} left out a result that leads to neither a relative URL nor one whose scheme is http, https, mailto or tel."));
            }

            return $isSafe;
        }));
    }
}
