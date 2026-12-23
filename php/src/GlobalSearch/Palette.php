<?php

declare(strict_types=1);

namespace Halogen\GlobalSearch;

use Halogen\Action\BoundActions;
use Halogen\Action\KeyBinding;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Conditions;
use Halogen\Http\ActionStates;
use Halogen\Http\ListRecords;
use Halogen\Http\ListTable;
use Halogen\Http\ListTables;
use Halogen\Http\RecordValues;
use Halogen\Http\RelatedUrls;
use Halogen\Http\ResourceAccess;
use Halogen\Http\SafeUrl;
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
use Halogen\Support\RecordKey;
use Halogen\Tenancy\Subscription;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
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
        private RelatedUrls $urls,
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
        $search = trim(mb_substr(trim($search), 0, self::MAX_SEARCH));
        if ($search === '') {
            return [];
        }
        $sources = [];
        foreach ($this->searched() as [$resource, $declared]) {
            $sources[$resource->slug()] = fn (): GlobalSearchResultGroup => new GlobalSearchResultGroup(
                Words::text($resource->navigationLabel()),
                $this->ofResource($resource, $declared, $search),
                resource: $resource->slug(),
            );
        }
        foreach ($this->panel->globalSearch->providers as $class) {
            /** @var GlobalSearchProvider $provider */
            $provider = $this->container->make($class);
            $sources[$class] = fn (): GlobalSearchResultGroup => new GlobalSearchResultGroup($provider->label(), $this->safe($class, $provider->results($search, $user)), provider: $provider->id());
        }
        $groups = [];
        $started = microtime(true);
        foreach ($sources as $name => $find) {
            // Someone waits for it as they type, so a slow source costs them the rest and not the whole answer.
            if (microtime(true) - $started > self::SECONDS) {
                Log::warning("The global search ran out of time before [{$name}].", ['panel' => $this->panel->id]);

                break;
            }
            $groups[] = $find();
        }

        return array_values(array_filter($groups, fn (GlobalSearchResultGroup $group): bool => $group->results !== []));
    }

    /** @return list<array{\Halogen\Resource<Model>, GlobalSearch}> In the order of their groups. */
    private function searched(): array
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
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<GlobalSearchResult>
     */
    private function ofResource(Resource $resource, GlobalSearch $declared, string $search): array
    {
        if (! $this->access->allows($resource, 'viewAny')) {
            return [];
        }
        // That a search finds a record tells what the column holds.
        $columns = ListTable::inLanguages($this->tables->open($resource, $declared->columns), $resource);
        $terms = $declared->splitsTerms ?? $this->panel->globalSearch->splitsTerms ? ListRecords::terms($search) : array_filter([trim(str_replace('"', '', $search))]);
        if ($columns === [] || $terms === []) {
            return [];
        }
        $query = $resource->scopedQuery();
        if ($declared->query !== null) {
            // The tenant's condition comes last, past what the closure can loosen.
            $query = $this->tenants->scope($resource, Conditions::grouped(($declared->query)($query, $search)));
        }
        $records = ListRecords::searching($resource, $query, $columns, $terms)
            ->orderByDesc($query->getModel()->getQualifiedKeyName())->limit($declared->limit)->get();

        return array_values(array_filter($records->map(fn (Model $record): ?GlobalSearchResult => $this->result($resource, $declared, $record))->all()));
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function result(Resource $resource, GlobalSearch $declared, Model $record): ?GlobalSearchResult
    {
        $page = $this->urls->page($resource, $record);
        if ($page === null) {
            return null;
        }
        $title = $resource->resolveRecordTitle();
        $details = $declared->details === null ? [] : ($declared->details)($record);
        $results = $this->safe($resource::class, [new GlobalSearchResult(
            $declared->title !== null ? ($declared->title)($record)
                : ($title === null || $this->tables->open($resource, [$title]) === [] ? null : $this->values->title($resource, $record))
                ?? Words::text($resource->modelLabel()).' '.RecordKey::of($record->getKey()),
            ($declared->url === null ? null : ($declared->url)($record)) ?? $page,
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
