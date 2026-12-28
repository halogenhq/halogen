<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Halogen\Action\BoundAction;
use Halogen\Eloquent\Conditions;
use Halogen\Eloquent\Dialect;
use Halogen\Http\Catalog;
use Halogen\Http\ListQuery;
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
    public function props(Request $request): array
    {
        $filters = $request->query->all()['filter'] ?? null;
        $key = is_array($filters) ? $filters['record_key'] ?? null : null;
        $resource = new ActivityResource($this->people(), array_map(self::placeLabel(...), $this->places), $this->events(), is_string($key) && $key !== '' ? $key : null);
        $table = $resource->listed();
        $asked = ListQuery::read($request, $table);
        $query = $this->reader->query()->where(fn (Builder $query) => $query->whereNull('resource')->orWhereIn('resource', array_map(strval(...), array_keys($this->places))));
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
        $perPage = $asked->perPage ?? $table->declared->defaultPageSize();
        $page = $asked->page ?? 1;
        [$rows, $links] = $this->rows($query, $asked->search, $page, $perPage);
        $kept = $request->query->all();
        unset($kept['page']);
        $icons = IconDrawings::in(array_map(fn (ResourceRecord $row): mixed => $row->attributes['entry'], $rows));
        $records = (new Paginator($rows, $perPage, $page, ['path' => $request->url()]))->appends($kept);

        return [
            'resource' => $this->schema->of($resource, $this->access->form($resource, [], null), $table),
            'records' => $records,
            'recordUrls' => new Map($links),
            ...($icons === null ? [] : ['recordIconNodes' => $icons]),
            'query' => $asked->toSchema(),
            'can' => new Map,
        ];
    }

    /** @return list<string> The resources whose records more than one tenant may reach, by their paths. */
    private function shared(): array
    {
        return array_map(strval(...), array_keys(array_filter($this->places, fn (Resource $resource): bool => ! $resource instanceof PageResource && ! $this->ownership->isOfOneTenant($resource))));
    }

    /**
     * One row more than the page has tells that another follows. The page's offset counts what the user sees alone, so that no
     * short page tells of a hidden record.
     *
     * @param  Builder<ActivityLogEntry>  $query
     * @return array{list<ResourceRecord>, array<string, string|null>}
     */
    private function rows(Builder $query, ?string $search, int $page, int $perPage): array
    {
        $skipped = ($page - 1) * $perPage;
        $rows = $links = [];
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
                if ($search !== null && $title === null && $entry->record_key !== $search) {
                    continue;
                }
                if ($skipped > 0) {
                    $skipped--;

                    continue;
                }
                $url = $record instanceof Model ? $this->urlOf($entry, $record) : null;
                $rows[] = [$entry, $title, $record, $url, $users, $sizes];
                if (count($rows) > $perPage) {
                    return [$this->read($rows), $links];
                }
                $links[$entry->id] = $url;
            }
            $before = $chunk === [] ? null : $chunk[count($chunk) - 1]->id;
        } while (count($chunk) === self::CHUNK);

        return [$this->read($rows), $links];
    }

    /**
     * @param  list<array{ActivityLogEntry, ?string, Model|false|null, ?string, array<string, Authenticatable>, array<string, int>}>  $rows  What `row()` takes.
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
    private function row(NamedRecords $named, ActivityLogEntry $entry, ?string $title, Model|false|null $record, ?string $url, array $users, array $sizes): ResourceRecord
    {
        $resource = $this->places[$entry->resource ?? ''] ?? null;
        $isOwn = $resource === null || ! $resource instanceof PageResource || $this->panel->accounts->profile !== $resource->page::class || $entry->user_id === ActivityReader::text(Auth::id());
        $projection = $resource === null ? null : $this->reader->projection($resource, $record ?: null);
        // The profile shows its user their own account alone.
        $read = $this->reader->entry($entry, $projection, $users, $sizes, $isOwn ? $projection?->changes($entry->changes, $named, $entry->tenant) ?? [] : [], $url);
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
