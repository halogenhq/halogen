<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Halogen\Action\ActionChange;
use Halogen\Eloquent\ModelCast;
use Halogen\Events\Origin;
use Halogen\Form\Field;
use Halogen\Form\ItemForm;
use Halogen\Form\ListField;
use Halogen\Form\RelatedRecord;
use Halogen\Form\Repeater;
use Halogen\Http\Links;
use Halogen\Http\PageResource;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordValues;
use Halogen\Http\RelatedItems;
use Halogen\Http\SavedItem;
use Halogen\Http\SavedItems;
use Halogen\PanelDefinition;
use Halogen\RelatedValues\Change as RelatedChange;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Support\JsonOrder;
use Halogen\Support\RecordKey;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Database\Eloquent\Casts\AsEncryptedArrayObject;
use Illuminate\Database\Eloquent\Casts\AsEncryptedCollection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Str;
use ReflectionMethod;

/**
 * Logs the panel's writes. Call it in a write's transaction, so that one which rolls back leaves no entry.
 *
 * @internal
 *
 * @phpstan-type Change array{field: string, old: mixed, new: mixed, masked?: true, label?: string, labels?: array<string, list<array{value: string, label: string, parent?: string}>>}
 */
#[Scoped]
final readonly class ActivityRecorder
{
    public function __construct(private Application $app, private CurrentTenant $tenant) {}

    /** @param \Halogen\Resource<Model> $resource */
    public function keeps(Resource $resource): bool
    {
        return $this->settings() !== null && PageResource::declared(self::own($resource))->hasActivityLog();
    }

    /**
     * The record as the database holds it before a write, or null where the panel logs none.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function snapshot(Resource $resource, Model $record): ?Model
    {
        return $this->keeps($resource) ? self::stored($record) : null;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Model|null  $before  Null for a new record.
     * @param  Model|null  $after  Null for a deleted one.
     * @param  string|null  $batch  What the records of one run share.
     * @param  array<string, RelatedChange>  $related  What changed of the values that another table holds.
     * @param  list<ActionChange>  $reported  What the action said that it changed.
     * @param  array<string, SavedItems>  $items  What the save did to the related records and the join rows that the form edits.
     */
    public function write(Resource $resource, string $event, ?Model $before, ?Model $after, ?string $batch = null, ?string $restoredFrom = null, array $related = [], array $reported = [], array $items = []): void
    {
        $record = $after ?? $before;
        if ($record === null || ! $this->keeps($resource)) {
            return;
        }
        $written = [...$this->changes($resource, $before, $after === null ? null : self::stored($after)), ...self::ofRelated($related, isNew: $before === null), ...$this->ofItems($resource, $items, isNew: $before === null)];
        $changes = [...$this->app->make(RecordTitles::class)->kept(self::fields($resource), $written, $after), ...self::ofReported($reported)];
        $this->add($event, self::own($resource)->declaredPath(), $record, $this->titleOf($resource, $record), $changes, $batch, $restoredFrom);
    }

    /**
     * What a relation manager linked to its owner and unlinked through a join table, on the owner's timeline.
     *
     * @param  list<Model>  $attached
     * @param  list<Model>  $detached
     */
    public function linked(ManagedResource $manager, array $attached = [], array $detached = []): void
    {
        [$holder, $owner] = [self::own($manager->holder), $manager->owner];
        if ($attached === [] && $detached === [] || ! $this->keeps($holder)) {
            return;
        }
        $name = $manager->registered->prop();
        $keyOf = fn (Model $record): string => RelatedItems::text($record->getKey());
        $change = ['field' => $name, 'old' => array_map($keyOf, $detached), 'new' => array_map($keyOf, $attached)];
        $labels = [];
        foreach ([...$attached, ...$detached] as $record) {
            $title = $this->titleOf($manager, $record);
            $title === null || $labels[] = ['value' => $keyOf($record), 'label' => $title];
        }
        $this->add(LoggedEvent::Updated->value, $holder->declaredPath(), $owner, $this->titleOf($holder, $owner), [$labels === [] ? $change : [...$change, 'labels' => [$name => $labels]]]);
    }

    /**
     * An action that ran on no record.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function ran(Resource $resource, string $action): void
    {
        if ($this->keeps($resource)) {
            $this->add($action, $resource instanceof PageResource && $resource->isPanelsOwn() ? null : self::own($resource)->declaredPath());
        }
    }

    /**
     * @param  list<Field>  $fields  Those that the user sees.
     * @param  array<string, mixed>  $before  What the page's data held.
     * @param  array<string, mixed>  $after
     */
    public function savedPage(PageResource $page, array $fields, array $before, array $after): void
    {
        if (! $this->keeps($page)) {
            return;
        }
        $changes = [];
        foreach ($fields as $field) {
            $name = $field->name();
            [$old, $new] = [self::plain($before[$name] ?? null), self::plain($after[$name] ?? null)];
            if (JsonOrder::same($old, $new) || RecordForm::isCurrentPassword($field)) {
                continue;
            }
            $changes[] = $field->isWriteOnly() ? self::masked($name) : ['field' => $name, 'old' => $old, 'new' => $new];
        }
        $this->add(LoggedEvent::PageSaved->value, $page->declaredPath(), changes: $changes);
    }

    /**
     * What concerns no record, such as a login.
     *
     * @param  array<string, int|string|null>  $details
     */
    public function security(PanelDefinition $panel, LoggedEvent $event, int|string|null $actor, array $details = [], ?string $path = null, ?string $tenant = null): void
    {
        if ($panel->activityLog === null || $actor === null) {
            return;
        }
        $changes = [];
        foreach ($details as $name => $value) {
            $changes[] = ['field' => $name, 'old' => null, 'new' => $value];
        }
        $this->insert($panel, $panel->activityLog, $event->value, (string) $actor, $path, null, $changes, tenant: $tenant ?? $this->tenantKey());
    }

    /** The user is gone, so the entry names them by its details alone. */
    public function accountDeleted(PanelDefinition $panel, string $account, ?string $ip): void
    {
        if ($panel->activityLog !== null) {
            $this->insert($panel, $panel->activityLog, LoggedEvent::AccountDeleted->value, null, null, null, [
                ['field' => 'account', 'old' => null, 'new' => $account],
                ['field' => 'ip', 'old' => null, 'new' => $ip],
            ], tenant: $this->tenantKey());
        }
    }

    /**
     * Whether the log keeps no value of the attribute: the model hides it, encrypts it or hashes it.
     */
    public static function isSecret(Model $record, string $name): bool
    {
        $cast = strtolower(ModelCast::of($record, $name) ?? '');

        return in_array($name, $record->getHidden(), true) || Str::startsWith($cast, ['encrypted', 'hashed', strtolower(AsEncryptedCollection::class), strtolower(AsEncryptedArrayObject::class)]);
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function titleOf(Resource $resource, Model $record): ?string
    {
        return $this->app->make(RecordTitles::class)->of($resource, $record);
    }

    /**
     * Whether the resource has a `recordTitleUsing()` of its own, which may read any column.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public static function wordsTitles(Resource $resource): bool
    {
        return (new ReflectionMethod($resource, 'recordTitleUsing'))->getDeclaringClass()->getName() !== Resource::class;
    }

    /** The resource whose timeline a write of the record is on: the record's own, whichever relation manager wrote it.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return \Halogen\Resource<Model>
     */
    public static function own(Resource $resource): Resource
    {
        return $resource instanceof ManagedResource ? $resource->related : $resource;
    }

    /**
     * What a write changed of the form's fields. The links to other records have no value of the record's own.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<Change>
     */
    public function changes(Resource $resource, ?Model $before, ?Model $after): array
    {
        $fields = self::fields($resource);
        $changes = $names = $lists = [];
        foreach ($fields as $field) {
            $name = $field->name();
            if (isset($names[$name]) || $field->related !== null || self::leavesOut($fields, $field)) {
                continue;
            }
            if ($field instanceof ListField) {
                $lists[$name] = $field;
            }
            $names[$name] = $field->isWriteOnly() || self::isSecret($before ?? $after ?? $field->column->holder(), $name);
        }
        $open = array_keys(array_filter($names, fn (bool $isSecret): bool => ! $isSecret));
        // A login of the host's own needs the recorder without a panel to read a record in.
        $values = $this->app->make(RecordValues::class);
        $old = $before === null ? [] : $values->attributes($before, $open);
        $new = $after === null ? [] : $values->attributes($after, $open);
        foreach ($names as $name => $isSecret) {
            if ($isSecret) {
                array_push($changes, ...(self::differs($before, $after, $name) ? [self::masked($name)] : []));

                continue;
            }
            $list = $lists[$name] ?? null;
            $change = ['field' => $name, 'old' => self::plain(self::withoutSecrets($list, $old[$name] ?? null)), 'new' => self::plain(self::withoutSecrets($list, $new[$name] ?? null))];
            if (! JsonOrder::same($change['old'], $change['new'])) {
                $changes[] = $change;
            }
        }

        return $changes;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<Field>
     */
    public static function fields(Resource $resource): array
    {
        return [...self::own($resource)->resolveForm()->fields, ...($resource instanceof ManagedResource ? $resource->resolveForm()->fields : [])];
    }

    /**
     * What a save did to the items of related records: each side whole, but for an item that stayed as it was, which keeps
     * its key alone.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, SavedItems>  $items
     * @return list<Change>
     */
    private function ofItems(Resource $resource, array $items, bool $isNew): array
    {
        $changes = [];
        foreach (array_intersect_key(RelatedItems::of(self::fields($resource)), $items) as $name => $list) {
            if ($list instanceof RelatedRecord) {
                array_push($changes, ...($list->manager === null ? $this->ofRecord($list, $items[$name]) : []));

                continue;
            }
            $change = $this->ofList($list, $items[$name]);
            $changes[] = $change === null ? self::masked($name) : ['field' => $name, 'old' => $isNew ? null : $change[0], 'new' => $change[1]];
        }

        return $changes;
    }

    /**
     * The one record that a layout edits, with a change of its own for each secret of it.
     *
     * @return list<Change>
     */
    private function ofRecord(RelatedRecord $layout, SavedItems $saved): array
    {
        [$name, $form, $item] = [$layout->name(), $layout->itemForms()[0], $saved->new[0]];
        [$old, $new, $secrets] = $this->sidesOf($form, $item);
        $lists = array_map(fn (string $secret): array => self::masked("{$name}.{$secret}"), $secrets);

        return [...(JsonOrder::same($old, $new) && $item->before !== null ? [] : [['field' => $name, 'old' => $old, 'new' => $new]]), ...$lists];
    }

    /**
     * @param  Repeater<*>  $list
     * @return array{list<array<string, mixed>>, list<array<string, mixed>>}|null Null where a secret changed, or what the form shows none of.
     */
    private function ofList(Repeater $list, SavedItems $saved): ?array
    {
        $form = $list->itemForms()[0];
        $key = (string) $list->keyName();
        [$sides, $isTold] = [[], array_filter([...$saved->old, ...$saved->new], fn (SavedItem $item): bool => $item->before === null || $item->after === null) !== []];
        foreach ([...$saved->old, ...$saved->new] as $item) {
            $id = spl_object_id($item);
            if (isset($sides[$id])) {
                continue;
            }
            [$old, $new, $secrets] = $item->hasChanged() ? $this->sidesOf($form, $item) : [[], [], []];
            if ($secrets !== []) {
                return null;
            }
            $isSame = JsonOrder::same($old, $new);
            $isTold = $isTold || ! $isSame;
            $sides[$id] = array_map(fn (?array $side): array => [...($isSame ? [] : $side ?? []), $key => $item->key], [$old, $new]);
        }
        $old = array_map(fn (SavedItem $item): array => $sides[spl_object_id($item)][0], $saved->old);
        $new = array_map(fn (SavedItem $item): array => $sides[spl_object_id($item)][1], $saved->new);

        return $isTold || array_column($old, $key) !== array_column($new, $key) ? [$old, $new] : null;
    }

    /**
     * What the form holds of an item before and after a save, and the names of the secrets that the save changed.
     *
     * @return array{array<string, mixed>|null, array<string, mixed>|null, list<string>}
     */
    private function sidesOf(ItemForm $form, SavedItem $item): array
    {
        $lists = RelatedItems::of($form->form->fields);
        $names = $secrets = [];
        $row = $item->after ?? $item->before;
        foreach ($form->form->fields as $field) {
            $name = $field->name();
            if ($row === null || self::leavesOut($form->form->fields, $field)) {
                continue;
            }
            if (! $field->isWriteOnly() && ! self::isSecret($row, $name)) {
                $names[$name] = $field instanceof ListField ? $field : null;
            } elseif ($item->after !== null && self::differs($item->before, $item->after, $name)) {
                $secrets[] = $name;
            }
        }
        $values = $this->app->make(RecordValues::class);
        $read = function (?Model $row) use ($values, $names, $form): ?array {
            if ($row === null) {
                return null;
            }
            $held = $values->attributes($row, array_keys($names));
            $key = $form->key === null ? [] : [$form->key => RecordKey::of($row->getAttribute($form->key))];

            return [...$key, ...Arr::map($names, fn (?ListField $list, string $name): mixed => self::plain(self::withoutSecrets($list, $held[$name] ?? null)))];
        };
        [$old, $new] = [$read($item->before), $read($item->after)];
        foreach ($item->lists as $name => $saved) {
            $under = $lists[$name];
            $change = $under instanceof Repeater ? $this->ofList($under, $saved) : null;
            if ($change === null) {
                $secrets[] = $name;
            } else {
                $old === null || $old[$name] = $change[0];
                $new === null || $new[$name] = $change[1];
            }
        }

        return [$old, $new, $secrets];
    }

    /**
     * Whether the record holds no value of the field's own: an input or the links to other records.
     *
     * @param  list<Field>  $fields  Those of its form.
     */
    public static function leavesOut(array $fields, Field $field): bool
    {
        return $field->isInput() || isset(Links::of($fields)[$field->name()]) || isset(RelatedItems::of($fields)[$field->name()]);
    }

    /**
     * @param  array<string, RelatedChange>  $changes
     * @return list<Change>
     */
    public static function ofRelated(array $changes, bool $isNew = false): array
    {
        return array_map(fn (string $name, RelatedChange $change): array => ['field' => $name, 'old' => $isNew ? null : self::plain($change->old), 'new' => self::plain($change->new)], array_keys($changes), array_values($changes));
    }

    /**
     * @param  list<ActionChange>  $changes
     * @return list<Change>
     */
    private static function ofReported(array $changes): array
    {
        return array_map(fn (ActionChange $change): array => [...($change->isSecret ? self::masked($change->name) : ['field' => $change->name, 'old' => self::plain($change->old), 'new' => self::plain($change->new)]), 'label' => $change->label], $changes);
    }

    /** The items of a list without what the form never shows of them, such as a password. */
    public static function withoutSecrets(?ListField $list, mixed $value): mixed
    {
        if ($list === null || ! is_array($value)) {
            return $value;
        }

        return $list->map($value, function (array $item, ItemForm $form): array {
            foreach ($form->form->fields as $field) {
                if ($field->isWriteOnly()) {
                    unset($item[$field->name()]);
                } elseif ($field instanceof ListField && isset($item[$field->name()])) {
                    $item[$field->name()] = self::withoutSecrets($field, $item[$field->name()]);
                }
            }

            return $item;
        }, keepsOthers: true);
    }

    private static function differs(?Model $before, ?Model $after, string $name): bool
    {
        [$old, $new] = [$before?->getAttributes()[$name] ?? null, $after?->getAttributes()[$name] ?? null];
        if ($before === null || $after === null || $old === null || $new === null) {
            return $old !== $new;
        }

        // An encrypted value has another text each time that it is written.
        return ! $before->newInstance([], true)->setRawAttributes([$name => $old], true)->setRawAttributes([$name => $new])->originalIsEquivalent($name);
    }

    private static function stored(Model $record): Model
    {
        $stored = clone $record;

        /** @var array<string, mixed> $attributes */
        $attributes = $record->getRawOriginal();

        return $stored->setRawAttributes($attributes, true)->unsetRelations();
    }

    /** As the log's column holds it, so that one value isn't told from itself. */
    private static function plain(mixed $value): mixed
    {
        return json_decode(json_encode($value, JSON_THROW_ON_ERROR), true, flags: JSON_THROW_ON_ERROR);
    }

    /** @return Change */
    private static function masked(string $name): array
    {
        return ['field' => $name, 'old' => null, 'new' => null, 'masked' => true];
    }

    /** @param list<Change> $changes */
    private function add(string $event, ?string $path, ?Model $record = null, ?string $title = null, array $changes = [], ?string $batch = null, ?string $restoredFrom = null): void
    {
        $panel = $this->app->make(PanelDefinition::class);
        $settings = $this->settings();
        $actor = Auth::id();
        $key = $record?->getKey();
        if ($settings !== null && ($actor !== null || $record !== null)) {
            $this->insert($panel, $settings, $event, $actor === null ? null : (string) $actor, $path, is_scalar($key) ? (string) $key : null, $changes, $batch, $restoredFrom, $this->tenantKey(), $title);
        }
    }

    /** @param list<Change> $changes */
    private function insert(PanelDefinition $panel, ActivityLogSettings $settings, string $event, ?string $actor, ?string $path, ?string $key, array $changes, ?string $batch = null, ?string $restoredFrom = null, ?string $tenant = null, ?string $title = null): void
    {
        $settings->model::query()->forceCreate([
            'user_id' => $actor,
            'panel' => $panel->id,
            'resource' => $path === '' ? null : $path,
            'record_key' => $key,
            'record_title' => $title,
            'event' => $event,
            'batch' => $batch,
            'tenant' => $tenant,
            'origin' => Origin::current()?->toArray(),
            'changes' => $changes,
            'restored_from' => $restoredFrom,
        ]);
    }

    private function tenantKey(): ?string
    {
        $key = $this->tenant->get()?->getKey();

        return is_scalar($key) ? (string) $key : null;
    }

    private function settings(): ?ActivityLogSettings
    {
        return $this->app->bound(PanelDefinition::class) ? $this->app->make(PanelDefinition::class)->activityLog : null;
    }
}
