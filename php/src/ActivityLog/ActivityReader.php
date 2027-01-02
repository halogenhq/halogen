<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Closure;
use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Action\Page;
use Halogen\Eloquent\Conditions;
use Halogen\Eloquent\Dialect;
use Halogen\Entries\Entry;
use Halogen\Events\Origin;
use Halogen\Form\Field;
use Halogen\Form\Layout;
use Halogen\Http\Answers;
use Halogen\Http\Catalog;
use Halogen\Http\NoRecord;
use Halogen\Http\OptionalScroll;
use Halogen\Http\PageResource;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordValues;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Http\SharedPanel;
use Halogen\Icons\IconDrawings;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Relations\RegisteredManager;
use Halogen\Relations\RelationManagers;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\ActivityChange;
use Halogen\Schema\ActivityEntry;
use Halogen\Schema\ActivityKind;
use Halogen\Schema\ActivityOrigin;
use Halogen\Schema\ActivityPage;
use Halogen\Schema\ActivityRestoredFrom;
use Halogen\Support\Name;
use Halogen\Table\Column;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Pagination\Cursor;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Str;
use Inertia\ScrollMetadata;

/**
 * Reads the log for the user of the request.
 *
 * @internal
 *
 * @phpstan-import-type Change from ActivityRecorder
 */
final readonly class ActivityReader
{
    private const string CURSOR = 'activity';

    private const int PER_PAGE = 20;

    public function __construct(
        private PanelDefinition $panel,
        private PanelResources $resources,
        private ActivityRecorder $recorder,
        private ResourceAccess $access,
        private ResourceActions $actions,
        private RecordForm $form,
        private RecordValues $values,
        private SharedPanel $shared,
        private CurrentTenant $tenant,
        private Answers $answers,
        private RecordTitles $titles,
        private RelationManagers $managers,
    ) {}

    /** @return Builder<ActivityLogEntry> */
    public function query(): Builder
    {
        $model = $this->panel->activityLog->model ?? ActivityLogEntry::class;

        return $model::query()->where('panel', $this->panel->id);
    }

    /**
     * Whether the user reads the record's entries. The policy's `viewActivity()` decides after `view()`, where it has one.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function reads(Resource $resource, Model $record): bool
    {
        return $this->recorder->keeps($resource) && $this->access->readsActivity($resource, $record);
    }

    /**
     * The View page's own props of the timeline. Empty where the user doesn't read it.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<string, mixed>
     */
    public function props(Request $request, Resource $resource, Model $record): array
    {
        if (! $this->reads($resource, $record)) {
            return [];
        }
        $ability = $this->panel->activityLog?->ability;
        $tenant = $this->tenant->get();

        return [
            'hasActivity' => true,
            'activity' => $this->timeline($request, $resource, $record),
            ...($ability === null || ! $this->answers->inspect($ability)->allowed() ? [] : ['activityUrl' => route("halogen.{$this->panel->id}.activity.index", [
                ...($tenant === null ? [] : ['tenant' => $this->panel->tenancy->keyOf($tenant)]),
                'filter' => ['resource' => [$resource->declaredPath()], 'record_key' => self::text($record->getKey())],
            ], false)]),
        ];
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return OptionalScroll<*>
     */
    private function timeline(Request $request, Resource $resource, Model $record): OptionalScroll
    {
        $metadata = null;
        $cursor = self::cursor($request);
        $page = function () use ($resource, $record, $cursor, &$metadata): ActivityPage {
            $found = $this->query()->where('resource', $resource->declaredPath())->where('record_key', self::text($record->getKey()))->orderByDesc('id')
                // Null would read the request's own.
                ->cursorPaginate(self::PER_PAGE, cursorName: self::CURSOR, cursor: $cursor ?? '');
            $metadata = new ScrollMetadata(self::CURSOR, $found->previousCursor()?->encode(), $found->nextCursor()?->encode(), $cursor?->encode() ?? 1);
            $entries = array_values($found->items());
            $projection = $this->projection($resource, $record);
            $restore = ActivityRestore::offered($resource, $record, $projection, $this->access);
            $sources = $this->sources($entries);
            $users = $this->users($entries);
            $sizes = $this->batchSizes($entries);

            $named = $this->named($resource, $entries);

            $shown = array_map(function (ActivityLogEntry $entry) use ($resource, $record, $projection, $restore, $sources, $users, $sizes, $named): ActivityEntry {
                $changes = $projection->changes($entry->changes, $named, $entry->tenant);
                $restorable = array_map(fn (ActivityChange $change): bool => $change->component !== Absent::Property && $restore?->refusal($entry, $changes, $change->field) === null && $restore !== null, $changes);

                return $this->entry($entry, $projection, $users, $sizes, array_map(
                    fn (ActivityChange $change, bool $isRestorable): ActivityChange => $isRestorable
                        ? new ActivityChange($change->field, $change->label, $change->new, $change->old, $change->component, $change->itemKeys, $change->masked, $change->optionLabels, true)
                        : $change,
                    $changes,
                    $restorable,
                ), restoreUrl: in_array(true, $restorable, true) ? $this->resources->url($resource, 'activity.restore.show', $record, ['entry' => $entry->id]) : null, source: $sources[$entry->restored_from ?? ''] ?? null);
            }, $entries);

            return new ActivityPage($shown, IconDrawings::in($shown) ?? Absent::Property);
        };

        return new OptionalScroll($page, metadata: function () use (&$metadata): ScrollMetadata {
            assert($metadata instanceof ScrollMetadata);

            return $metadata;
        });
    }

    /**
     * @param  array<string, Authenticatable>  $users  By their keys.
     * @param  array<string, int>  $sizes  Of the runs, by their batches.
     * @param  list<ActivityChange>  $changes
     */
    public function entry(ActivityLogEntry $entry, ?ActivityProjection $projection, array $users, array $sizes, array $changes = [], ?string $recordUrl = null, ?string $restoreUrl = null, ?ActivityRestoredFrom $source = null): ActivityEntry
    {
        $event = LoggedEvent::tryFrom($entry->event);
        // A host may name an action after one of the panel's events. A security event is of no record.
        $event = $event?->kind() === ActivityKind::Security && $entry->record_key !== null ? null : $event;
        $isSecurity = $event?->kind() === ActivityKind::Security;
        $actor = $users[$entry->user_id ?? ''] ?? null;

        $origin = Origin::from($entry->origin);
        $impersonator = $users[$origin->impersonator ?? ''] ?? null;

        return new ActivityEntry(
            changes: $isSecurity ? self::details($entry) : $changes,
            createdAt: $entry->created_at->toIso8601ZuluString(),
            event: $entry->event,
            id: $entry->id,
            kind: $event?->kind() ?? ($entry->batch === null ? ActivityKind::Action : ActivityKind::BulkAction),
            label: $event === null ? $this->ran($entry->event, $projection->actions[$entry->event] ?? null) : Catalog::current()->message("activity.event.{$event->value}"),
            actor: $actor === null ? Absent::Property : $this->shared->user($actor),
            batchSize: $event === null && $entry->batch !== null ? $sizes[$entry->batch] ?? 1 : Absent::Property,
            origin: $origin === null ? Absent::Property : new ActivityOrigin($origin->kind, $origin->client ?? Absent::Property, $origin->conversation ?? Absent::Property, $impersonator === null ? Absent::Property : $this->shared->user($impersonator)->name),
            recordKey: $entry->record_key ?? Absent::Property,
            recordUrl: $recordUrl ?? Absent::Property,
            resource: $entry->resource ?? Absent::Property,
            restoreUrl: $restoreUrl ?? Absent::Property,
            restoredFrom: $source ?? Absent::Property,
        );
    }

    /** What a run of the action reads as: its own past label, the catalog's name of the event, or that it ran. */
    public function ran(string $event, ?BoundAction $action): string
    {
        $catalog = Catalog::current();

        return $action?->own()->pastLabel
            ?? $catalog->find("activity.event.{$event}")
            ?? ($action === null ? (new Name($event))->label() : $catalog->message('activity.ran', ['label' => $action->label()]));
    }

    /**
     * What the user reads of the record's entries. Without a record, a field that its policy decides for each one stays out.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function projection(Resource $resource, ?Model $record): ActivityProjection
    {
        $fields = $this->form->fields($resource, $record);

        return new ActivityProjection(
            $resource instanceof PageResource ? ($resource->isPanelsOwn() ? '' : $resource->page->title()) : $resource->modelLabel(),
            $this->access->form($resource, $fields, $record),
            $record ?? ($resource instanceof PageResource ? new NoRecord : new ($resource->model())),
            $this->actionsOf($resource),
            $this->values,
            function (string $prop) use ($resource, $record): ?string {
                $registered = $this->managersOf($resource)[$prop] ?? null;
                // Without a record, nobody can tell whether the host shows the manager on it.
                $isVisible = $registered !== null && ($record === null ? ! $registered->overrides('isVisible') : $registered->manager->isVisible($record));

                return $isVisible ? $registered->manager->shownTitle($registered->owner) : null;
            },
        );
    }

    /**
     * The relation managers whose related records the user lists, by their props.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<string, RegisteredManager>
     */
    private function managersOf(Resource $resource): array
    {
        $managers = [];
        foreach ($this->managers->of($resource) as $registered) {
            $related = $this->resources->ofModel($registered->related());
            if ($related !== null && $this->access->shares($related)) {
                $managers[$registered->prop()] = $registered;
            }
        }

        return $managers;
    }

    /**
     * The related records that the entries of one resource name.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<ActivityLogEntry>  $entries
     */
    public function named(Resource $resource, array $entries): NamedRecords
    {
        $changes = array_map(fn (ActivityLogEntry $entry): array => $entry->changes, $entries);
        $props = array_filter(array_column(array_merge(...$changes), 'field'), RegisteredManager::isProp(...));
        $linked = $props === [] ? [] : array_intersect_key($this->managersOf($resource), array_flip($props));

        return $this->titles->named(ActivityRecorder::fields($resource), $changes, array_filter(array_map(
            fn (RegisteredManager $registered): ?Resource => $this->resources->ofModel($registered->related()),
            $linked,
        )));
    }

    /**
     * What the user reads of the changes that a write of theirs would make.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Change>  $changes
     * @return list<ActivityChange>
     */
    public function changes(Resource $resource, ActivityProjection $projection, array $changes): array
    {
        return $projection->changes($changes, $this->titles->named(ActivityRecorder::fields($resource), [$changes]), NamedRecords::keyOf($this->tenant->get()));
    }

    /**
     * Whether the user sees all that the record's title shows: its column, or every one where the resource words it.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function showsTitle(Resource $resource, ?Model $record): bool
    {
        $name = ActivityRecorder::wordsTitles($resource) ? null : $resource->resolveRecordTitle()?->name();
        if ($name !== null && ActivityRecorder::isSecret($record ?? new ($resource->model()), $name)) {
            return false;
        }
        $shown = $this->access->form($resource, [], $record);
        $hidden = [
            ...array_filter([...$resource->resolveTable()->columns, ...$resource->resolveForm()->fields], fn (Column|Field $item): bool => ! $this->access->shows($resource, $item, $record)),
            ...array_filter($resource->resolveInfolist()->entries ?? [], fn (Entry $entry): bool => ! $shown->shows($entry->shown)),
        ];

        return ! array_any($hidden, fn (Column|Field|Entry $item): bool => $name === null || $item->name() === $name);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<string, BoundAction>
     */
    public function actionsOf(Resource $resource): array
    {
        $form = $resource->resolveForm();
        $items = array_merge([], ...array_map(fn (Field|Layout $part): array => $part->actions(), [...$form->fields, ...$form->layouts()]));
        $pages = $resource instanceof PageResource ? [Page::Index] : [Page::Index, Page::Create];
        $places = [
            $this->actions->ofRows($resource),
            $this->actions->ofToolbar($resource),
            ...array_map(fn (Page $page): BoundActions => $this->actions->ofHeader($resource, $page), $pages),
            ...array_map(fn (Closure $header): BoundActions => $header(), $resource instanceof PageResource ? [] : $this->actions->recordPages($resource)),
            $this->actions->inLayout($resource, $items),
        ];
        $actions = [];
        foreach ($places as $place) {
            foreach ($place->all() as $action) {
                foreach ([$action, ...$action->footers] as $one) {
                    $actions[$one->name] ??= $one;
                }
            }
        }

        return $actions;
    }

    /**
     * @param  list<ActivityLogEntry>  $entries
     * @return array<string, Authenticatable> By their keys. One whose account is gone stays out.
     */
    public function users(array $entries): array
    {
        $keys = array_merge(...array_map(fn (ActivityLogEntry $entry): array => [$entry->user_id, $entry->origin['impersonator'] ?? null], $entries));

        return $this->usersOf(array_values(array_unique(array_filter($keys, is_string(...)))));
    }

    /**
     * @param  list<string>  $keys
     * @return array<string, Authenticatable>
     */
    public function usersOf(array $keys): array
    {
        $model = $this->userModel();
        if ($model !== null) {
            $keys = array_filter($keys, fn (string $key): bool => Conditions::takesKey($model, $model->getKeyName(), $key));
            $found = $keys === [] ? [] : $model->newQueryWithoutScopes()->whereIn($model->getQualifiedKeyName(), $keys)->get()->all();
        } else {
            $provider = Auth::createUserProvider(config()->string("auth.guards.{$this->panel->guard}.provider"));
            $found = array_map(fn (string $key): ?Authenticatable => $provider?->retrieveById($key), $keys);
        }

        return self::byKey($found);
    }

    /** @return array<string, Authenticatable> Those who have an entry in the panel's log, by their keys. */
    public function actors(): array
    {
        $entries = $this->query();
        $model = $this->userModel();
        // A log or an account of another database can't join the other.
        if ($model === null || $model->getConnection()->getName() !== $entries->getModel()->getConnection()->getName()) {
            return $this->usersOf(array_values($entries->whereNotNull('user_id')->distinct()->toBase()->pluck('user_id')->map(self::text(...))->all()));
        }
        $users = $model->newQueryWithoutScopes();

        return self::byKey($users->whereExists($entries->where('user_id', '=', Dialect::text($users, $model->getKeyName())))->get()->all());
    }

    private function userModel(): ?Model
    {
        $class = config('auth.providers.'.config()->string("auth.guards.{$this->panel->guard}.provider").'.model');

        return is_string($class) && is_a($class, Model::class, true) ? new $class : null;
    }

    /**
     * @param  array<Authenticatable|Model|null>  $users
     * @return array<string, Authenticatable>
     */
    private static function byKey(array $users): array
    {
        $found = [];
        foreach ($users as $user) {
            if ($user instanceof Authenticatable) {
                $found[self::text($user->getAuthIdentifier())] = $user;
            }
        }

        return $found;
    }

    /**
     * @param  list<ActivityLogEntry>  $entries
     * @return array<string, int>
     */
    public function batchSizes(array $entries): array
    {
        $batches = array_values(array_unique(array_filter(array_map(fn (ActivityLogEntry $entry): ?string => $entry->batch, $entries), is_string(...))));

        /** @var array<string, int> */
        return $batches === [] ? [] : $this->query()->whereIn('batch', $batches)->groupBy('batch')->selectRaw('batch, count(*) as size')->toBase()->pluck('size', 'batch')->map(fn (mixed $size): int => is_numeric($size) ? (int) $size : 1)->all();
    }

    /**
     * The entries whose values these restored. One that the panel pruned is left out.
     *
     * @param  list<ActivityLogEntry>  $entries
     * @return array<string, ActivityRestoredFrom>
     */
    private function sources(array $entries): array
    {
        $ids = array_values(array_unique(array_filter(array_map(fn (ActivityLogEntry $entry): ?string => $entry->restored_from, $entries), is_string(...))));
        $sources = [];
        foreach ($ids === [] ? [] : $this->query()->whereKey($ids)->get() as $source) {
            $sources[$source->id] = new ActivityRestoredFrom($source->created_at->toIso8601ZuluString(), $source->id);
        }

        return $sources;
    }

    /** @return list<ActivityChange> */
    private static function details(ActivityLogEntry $entry): array
    {
        return array_map(fn (array $detail): ActivityChange => new ActivityChange($detail['field'], Catalog::current()->message("activity.detail.{$detail['field']}"), self::worded($detail['field'], $detail['new']), null), $entry->changes);
    }

    private static function worded(string $detail, mixed $value): mixed
    {
        return match (true) {
            $detail !== 'factor' => $value,
            $value === 'recovery_code' => Catalog::current()->message('auth.multi_factor.recovery_code'),
            in_array($value, ['app', 'email', 'passkey'], true) => Catalog::current()->message("auth.multi_factor.{$value}.label"),
            default => $value,
        };
    }

    private static function cursor(Request $request): ?Cursor
    {
        $sent = $request->query(self::CURSOR);
        $cursor = is_string($sent) ? Cursor::fromEncoded($sent) : null;
        $id = $cursor?->toArray()['id'] ?? null;

        return is_string($id) && Str::isUlid($id) ? $cursor : null;
    }

    public static function text(mixed $key): string
    {
        return is_scalar($key) ? (string) $key : '';
    }
}
