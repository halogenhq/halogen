<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Generator;
use Halogen\Action\BoundAction;
use Halogen\Eloquent\Conditions;
use Halogen\Eloquent\Dialect;
use Halogen\Export\Cell;
use Halogen\Export\Sheet;
use Halogen\Http\Catalog;
use Halogen\Http\ListQuery;
use Halogen\Http\ListTable;
use Halogen\Http\PageResource;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceSchema;
use Halogen\Http\SharedPanel;
use Halogen\Icons\IconDrawings;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\ActivityEntry;
use Halogen\Schema\ActivityKind;
use Halogen\Schema\ActivityOriginKind;
use Halogen\Schema\Exporter;
use Halogen\Schema\Map;
use Halogen\Schema\ResourceRecord;
use Halogen\Stores\ChecksExistence;
use Halogen\Support\RecordKey;
use Halogen\Table\ValueFilter;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\HasTenants;
use Halogen\Tenancy\Subscription;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Pagination\Paginator;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Str;

/**
 * The Activity page: every entry of the log that its user may read.
 *
 * @internal
 *
 * @phpstan-type Row array{ActivityLogEntry, ?string, Model|false|null, array<string, Authenticatable>, array<string, int>}
 */
final class ActivityListing
{
    // The policies can't join the query, so the page reads the entries in chunks and keeps those that its user may see.
    private const int CHUNK = 100;

    /** @var array<string, \Halogen\Resource<Model>> What the user lists, by its path. */
    private readonly array $places;

    /** @var array<string, array<string, BoundAction>> By the place, and '' for the panel's own. */
    private readonly array $actions;

    /** @var array<string, bool> Whether each user is of the tenant. */
    private array $members = [];

    public function __construct(
        private readonly PanelDefinition $panel,
        private readonly PanelResources $resources,
        private readonly ActivityReader $reader,
        private readonly ActivityRecorder $recorder,
        private readonly ResourceAccess $access,
        private readonly ResourceSchema $schema,
        private readonly SharedPanel $shared,
        private readonly CurrentTenant $tenant,
        private readonly TenantOwnership $ownership,
        Subscription $subscription,
    ) {
        $places = $actions = [];
        foreach ($subscription->opened([...$resources->all(), ...$resources->pages()]) as $resource) {
            if ($resource->declaredPath() !== '' && $recorder->keeps($resource) && $access->allows($resource, 'viewAny')) {
                $places[$resource->declaredPath()] = $resource;
                $actions[$resource->declaredPath()] = $reader->actionsOf($resource);
            }
        }
        $actions[''] = array_merge([], ...array_map($reader->actionsOf(...), array_values([
            ...$resources->menus(),
            ...array_filter($resources->pages(), fn (PageResource $page): bool => $page->path() === ''),
        ])));
        [$this->places, $this->actions] = [$places, $actions];
    }

    /** @return array<string, mixed> */
    public function props(Request $request, Exporter|Absent $exporter): array
    {
        [$resource, $table, $asked, $query] = $this->asked($request);
        $perPage = $asked->perPage ?? $table->declared->defaultPageSize();
        $page = $asked->page ?? 1;
        // The page's offset counts what the user sees alone, so that no short page tells of a hidden record.
        $skipped = ($page - 1) * $perPage;
        $rows = [];
        foreach ($this->seen($query, $asked->search) as $row) {
            if ($skipped > 0) {
                $skipped--;

                continue;
            }
            $rows[] = $row;
            // One more than the page has tells that another follows.
            if (count($rows) > $perPage) {
                break;
            }
        }
        $rows = $this->read($rows);
        $entries = array_map(fn (ResourceRecord $row): mixed => $row->attributes['entry'], array_slice($rows, 0, $perPage));
        $links = [];
        foreach ($entries as $entry) {
            assert($entry instanceof ActivityEntry);
            $links[$entry->id] = $entry->recordUrl instanceof Absent ? null : $entry->recordUrl;
        }
        $kept = $request->query->all();
        unset($kept['page']);
        $icons = IconDrawings::in($entries);
        $records = (new Paginator($rows, $perPage, $page, ['path' => $request->url()]))->appends($kept);

        return [
            'resource' => $this->schema->of($resource, $this->access->form($resource, [], null), $table, exporter: $exporter),
            'records' => $records,
            'recordUrls' => new Map($links),
            ...($icons === null ? [] : ['recordIconNodes' => $icons]),
            'query' => $asked->toSchema(),
            'can' => new Map,
        ];
    }

    /**
     * Every entry that the page would show, whichever page it is on.
     *
     * @return Generator<int, list<Cell>>
     */
    public function exported(Request $request, Sheet $sheet, string $timezone): Generator
    {
        [, , $asked, $query] = $this->asked($request);
        $entries = function () use ($asked, $query): Generator {
            $rows = [];
            foreach ($this->seen($query, $asked->search) as $row) {
                $rows[] = $row;
                if (count($rows) === self::CHUNK) {
                    yield from $this->read($rows);
                    $rows = [];
                }
            }
            yield from $this->read($rows);
        };

        return ActivityExport::rows($sheet, $entries(), $this->labels(), $timezone);
    }

    /**
     * What the query string asks of the log.
     *
     * @return array{ActivityResource, ListTable, ListQuery, Builder<ActivityLogEntry>}
     */
    private function asked(Request $request): array
    {
        $filters = $request->query->all()['filter'] ?? null;
        $key = is_array($filters) ? $filters['record_key'] ?? null : null;
        $resource = new ActivityResource($this->people(), $this->labels(), $this->events(), is_string($key) && $key !== '' ? $key : null);
        $table = $resource->listed();
        $asked = ListQuery::read($request, $table);
        $query = $this->reader->query()->where(fn (Builder $query) => $query->whereNull('resource')->orWhereIn('resource', [...array_map(strval(...), array_keys($this->places)), ActivityResource::SLUG]));
        if ($this->tenant->get() !== null) {
            $query->where(fn (Builder $query) => $query->where('tenant', $this->tenantKey())->orWhereNull('tenant')->orWhereIn('resource', $this->shared()));
        }
        foreach ($table->filters as $filter) {
            if ($filter instanceof ValueFilter && isset($asked->filters[$filter->name])) {
                $filter->apply($query, $asked->filters[$filter->name]);
            }
        }
        if ($asked->search !== null) {
            $query->where(function (Builder $query) use ($asked): void {
                $query->where('record_key', $asked->search);
                Dialect::whereContains($query, 'record_title', $asked->search, 'or');
            });
        }

        return [$resource, $table, $asked, $query];
    }

    /** @return array<int|string, string> What the filter by resource offers, by the path that the entries have. */
    private function labels(): array
    {
        $labels = array_map(self::placeLabel(...), $this->places);

        return $this->panel->activityLog?->exportAbility === null ? $labels : $labels + [ActivityResource::SLUG => Catalog::current()->message('activity.title')];
    }

    /** @return list<string> The resources whose records more than one tenant may reach, by their paths. */
    private function shared(): array
    {
        return array_map(strval(...), array_keys(array_filter($this->places, fn (Resource $resource): bool => ! $resource instanceof PageResource && ! $this->ownership->isOfOneTenant($resource))));
    }

    /**
     * The entries that the user sees, the newest first.
     *
     * @param  Builder<ActivityLogEntry>  $query
     * @return Generator<int, Row>
     */
    private function seen(Builder $query, ?string $search): Generator
    {
        $before = null;
        do {
            /** @var list<ActivityLogEntry> $chunk */
            $chunk = (clone $query)->when($before !== null, fn (Builder $query) => $query->where('id', '<', $before))->orderByDesc('id')->limit(self::CHUNK)->get()->all();
            $reached = $this->reached($chunk);
            $users = $this->reader->users($chunk);
            $sizes = $this->reader->batchSizes($chunk);
            foreach ($chunk as $entry) {
                if (! $this->isSeen($entry, $reached, $users)) {
                    continue;
                }
                $record = $reached[$entry->resource ?? ''][$entry->record_key ?? ''] ?? null;
                $title = $this->titleOf($entry, $record ?: null);
                // The query finds a title that the user may not see, which a match would tell them.
                if ($search === null || $title !== null || $entry->record_key === $search) {
                    yield [$entry, $title, $record, $users, $sizes];
                }
            }
            $before = $chunk === [] ? null : $chunk[count($chunk) - 1]->id;
        } while (count($chunk) === self::CHUNK);
    }

    /**
     * @param  list<Row>  $rows
     * @return list<ResourceRecord>
     */
    private function read(array $rows): array
    {
        $entries = [];
        foreach ($rows as [$entry]) {
            $entries[$entry->resource ?? ''][] = $entry;
        }
        $named = [];
        foreach (array_intersect_key($entries, $this->places) as $path => $ofPlace) {
            $named[$path] = $this->reader->named($this->places[$path], $ofPlace);
        }

        return array_map(fn (array $row): ResourceRecord => $this->row($named[$row[0]->resource ?? ''] ?? NamedRecords::none(), ...$row), $rows);
    }

    /**
     * @param  array<string, array<string, Model|false>>  $reached
     * @param  array<string, Authenticatable>  $users
     */
    private function isSeen(ActivityLogEntry $entry, array $reached, array $users): bool
    {
        $isHere = $this->tenant->get() === null || $entry->tenant === $this->tenantKey();
        if ($entry->record_key !== null) {
            $record = $reached[$entry->resource ?? ''][$entry->record_key] ?? null;

            // A record that is gone belongs to the tenant that the write ran under.
            return $record instanceof Model || $record === false && $isHere;
        }
        if ($entry->resource !== null || $entry->tenant !== null) {
            return $isHere;
        }

        // A login is under no tenant. Its user is, and one of another tenant's stays unknown here.
        return $this->tenant->get() === null || $this->isMember($users[$entry->user_id ?? ''] ?? null);
    }

    private function isMember(?Authenticatable $user): bool
    {
        $tenant = $this->tenant->get();
        if ($tenant === null || ! $user instanceof HasTenants) {
            return false;
        }

        return $this->members[ActivityReader::text($user->getAuthIdentifier())] ??= $user->canAccessTenant($tenant);
    }

    /**
     * The records of the entries that the user may view, and false for one that is gone.
     *
     * @param  list<ActivityLogEntry>  $chunk
     * @return array<string, array<string, Model|false>> By the resource's path and the record's key.
     */
    private function reached(array $chunk): array
    {
        $keys = [];
        foreach ($chunk as $entry) {
            if ($entry->record_key !== null && isset($this->places[$entry->resource ?? ''])) {
                $keys[$entry->resource ?? ''][$entry->record_key] = $entry->record_key;
            }
        }
        $reached = [];
        foreach ($keys as $path => $wanted) {
            $resource = $this->places[$path];
            $model = new ($resource->model());
            $wanted = array_filter($wanted, fn (string $key): bool => Conditions::takesKey($model, $model->getKeyName(), $key));
            $parent = $resource->resolveParentRelationship()?->name();
            foreach ($resource->reachedQuery()->with($parent === null ? [] : [$parent])->whereKey(array_values($wanted))->get() as $record) {
                if ($this->access->reachesParent($resource, $record) && $this->reader->reads($resource, $record)) {
                    $reached[$path][ActivityReader::text($record->getKey())] = $record;
                }
            }
            $unseen = array_diff($wanted, array_map(strval(...), array_keys($reached[$path] ?? [])));
            if ($unseen === []) {
                continue;
            }
            $store = $resource->recordStore();
            if ($store !== null) {
                $gone = $store instanceof ChecksExistence ? array_filter($unseen, fn (string $key): bool => ! $store->exists($key)) : [];
                $reached[$path] = ($reached[$path] ?? []) + array_fill_keys($gone, false);

                continue;
            }
            $existing = $model->newQueryWithoutScopes()->whereKey(array_values($unseen))->toBase()->pluck($model->getKeyName())->map(ActivityReader::text(...))->all();
            foreach (array_diff($unseen, $existing) as $key) {
                $reached[$path][$key] = false;
            }
        }

        return $reached;
    }

    private function titleOf(ActivityLogEntry $entry, ?Model $record): ?string
    {
        $resource = $this->places[$entry->resource ?? ''] ?? null;

        return $entry->record_title !== null && $resource !== null && $this->reader->showsTitle($resource, $record) ? $entry->record_title : null;
    }

    private function urlOf(ActivityLogEntry $entry, Model $record): ?string
    {
        $resource = $this->places[$entry->resource ?? ''];

        return $resource->isSimple() || ! $resource->hasViewPage() ? null : $this->resources->url($resource, 'show', $record);
    }

    /**
     * @param  array<string, Authenticatable>  $users
     * @param  array<string, int>  $sizes
     */
    private function row(NamedRecords $named, ActivityLogEntry $entry, ?string $title, Model|false|null $record, array $users, array $sizes): ResourceRecord
    {
        $resource = $this->places[$entry->resource ?? ''] ?? null;
        $isOwn = $resource === null || ! $resource instanceof PageResource || $this->panel->accounts->profile !== $resource->page::class || $entry->user_id === ActivityReader::text(Auth::id());
        $projection = $resource === null ? null : $this->reader->projection($resource, $record ?: null);
        // The profile shows its user their own account alone.
        $read = $this->reader->entry($entry, $projection, $users, $sizes, $isOwn ? $projection?->changes($entry->changes, $named, $entry->tenant) ?? [] : [], $record instanceof Model ? $this->urlOf($entry, $record) : null);
        $label = $resource === null && $read->kind === ActivityKind::Action ? $this->reader->ran($entry->event, $this->actions[''][$entry->event] ?? null) : $read->label;
        $read = $label === $read->label ? $read : self::labelled($read, $label);

        $kind = $projection === null || $projection->label === '' || $read->kind === ActivityKind::Security ? null : Str::ucfirst($projection->label);
        $named = $title ?? $entry->record_key;

        return new ResourceRecord([
            'id' => $entry->id,
            'created_at' => $read->createdAt,
            'actor' => self::actor($read),
            'user_id' => $entry->user_id === null ? null : RecordKey::of($entry->user_id),
            'resource' => $entry->resource,
            // Without a record, the entry is about the resource or the page itself.
            'record' => $named ?? $kind,
            'record_kind' => $named === null ? null : $kind,
            'record_key' => $entry->record_key,
            'event' => $entry->event,
            'label' => is_int($read->batchSize) && $read->batchSize > 1 ? Catalog::fill(Catalog::current()->choice('activity.with_others', $read->batchSize - 1), ['label' => $label]) : $label,
            'entry' => $read,
        ]);
    }

    private static function labelled(ActivityEntry $read, string $label): ActivityEntry
    {
        return new ActivityEntry($read->changes, $read->createdAt, $read->event, $read->id, $read->kind, $label, $read->actor, $read->batchSize, $read->origin);
    }

    private static function actor(ActivityEntry $read): ?string
    {
        $name = $read->actor instanceof Absent ? null : $read->actor->name;

        return match (true) {
            $name === null, $read->origin instanceof Absent => $name,
            $read->origin->kind === ActivityOriginKind::Api => Catalog::current()->message('activity.via_api', ['name' => $name]),
            $read->origin->kind === ActivityOriginKind::Assistant => Catalog::current()->message('activity.via_assistant', ['name' => $name]),
            $read->origin->kind === ActivityOriginKind::Impersonation => $read->origin->impersonator instanceof Absent
                ? Catalog::current()->message('activity.by_someone_else', ['name' => $name])
                : Catalog::current()->message('activity.by', ['name' => $name, 'impersonator' => $read->origin->impersonator]),
            default => Catalog::current()->message('activity.via', ['name' => $name, 'client' => $read->origin->client instanceof Absent ? '' : $read->origin->client]),
        };
    }

    /** @return array<string, string> */
    private function people(): array
    {
        $people = [];
        foreach ($this->reader->actors() as $key => $user) {
            if ($this->tenant->get() === null || $this->isMember($user)) {
                $people[$key] = $this->shared->user($user)->name;
            }
        }
        asort($people, SORT_NATURAL | SORT_FLAG_CASE);

        return $people;
    }

    /** @return array<string, string> */
    private function events(): array
    {
        $events = [];
        foreach (LoggedEvent::cases() as $event) {
            $events[$event->value] = Catalog::current()->message("activity.event.{$event->value}");
        }
        if (array_any($this->places, fn (Resource $resource): bool => ! $resource instanceof PageResource && $resource->ownTable()->position !== null)) {
            $events['reorder'] = $this->reader->ran('reorder', null);
        }
        foreach ($this->actions as $actions) {
            foreach ($actions as $name => $action) {
                $events[$name] ??= $this->reader->ran($name, $action);
            }
        }

        return $events;
    }

    /** @param \Halogen\Resource<Model> $resource */
    private static function placeLabel(Resource $resource): string
    {
        return $resource instanceof PageResource ? $resource->page->title() : $resource->navigationLabel();
    }

    private function tenantKey(): string
    {
        return ActivityReader::text($this->tenant->get()?->getKey());
    }
}
