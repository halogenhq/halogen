<?php

declare(strict_types=1);

namespace Halogen\Relations;

use Closure;
use Halogen\Action\ActionGroup;
use Halogen\Action\BuiltinAction;
use Halogen\Action\CreateAction;
use Halogen\Action\Item;
use Halogen\Action\LinkAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Conditions;
use Halogen\Eloquent\Relation;
use Halogen\Export\Exporter;
use Halogen\Form\Field;
use Halogen\Form\Form;
use Halogen\Form\Group;
use Halogen\Form\OfferedRecords;
use Halogen\Form\RecordsSelect;
use Halogen\Form\RelatedRecord;
use Halogen\Imports\Importer;
use Halogen\Notification;
use Halogen\RelationManager;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Database\Eloquent\Relations\HasOneOrMany;
use Illuminate\Database\Eloquent\Relations\MorphMany;
use Illuminate\Database\Eloquent\Relations\MorphOneOrMany;
use Illuminate\Database\Eloquent\Relations\Pivot;
use Illuminate\Database\Eloquent\Relations\Relation as EloquentRelation;
use LogicException;
use SensitiveParameter;

/**
 * The related resource, kept to the records that one relation of one owner relates, with the manager's form and table. A
 * list, a write or an action that takes a resource takes this one, so nothing outside the relation is ever found.
 *
 * @internal
 *
 * @extends \Halogen\Resource<Model>
 */
final class ManagedResource extends Resource
{
    /** @var RelationManager<Model, Model>|\Halogen\Resource<Model> What the host wrote the form, the table and the hooks on. */
    public readonly RelationManager|Resource $host;

    /**
     * @param  \Halogen\Resource<Model>  $holder  The owner's resource.
     * @param  \Halogen\Resource<Model>  $related
     * @param  string  $ability  What the owner's policy has to allow, which each write asks again.
     * @param  bool  $isReadOnly  Whether the owner's View page shows it, without the built-in actions that write.
     */
    public function __construct(
        public readonly Resource $holder,
        public readonly RegisteredManager $registered,
        public readonly Model $owner,
        public readonly Resource $related,
        public readonly string $ability,
        public readonly bool $isReadOnly = false,
    ) {
        $this->model = $related->model();
        $this->host = $this->isNested() ? $related : $registered->manager;
    }

    /**
     * The resource's class as the host wrote it, for an event.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return class-string<\Halogen\Resource<Model>>
     */
    public static function classOf(Resource $resource): string
    {
        return $resource instanceof self ? $resource->related::class : $resource::class;
    }

    public function form(Columns $columns): Form
    {
        $form = $this->host->form($columns);
        $row = $this->registered->manager->joinRowForm();
        $join = $row === null ? null : $this->join();
        if ($row === null || $join === null || ! $this->owner->exists) {
            return $form;
        }

        return $form->with(Group::over(RelatedRecord::ofJoinRow($this, $join->getPivotClass(), $row))->hiddenOn(Operation::Create)->columnsOf($row));
    }

    public function hasStickyFormActions(): bool
    {
        return false;
    }

    public function table(Columns $columns): Table
    {
        $table = $this->host->table($columns);
        if ($this->isNested()) {
            $table = $table->amongManagers();
        }

        return $this->isReadOnly ? $table->withoutBuiltinWrites() : $table;
    }

    public function indexHeaderActions(): array
    {
        $actions = array_values(array_filter($this->registered->headerActions(), fn (Item|string $item): bool => $item instanceof Item && ! RegisteredManager::isOfOwner($item)));

        return $this->isReadOnly ? ActionGroup::filter($actions, BuiltinAction::isOnReadOnly(...)) : $actions;
    }

    public function export(Columns $columns): ?Exporter
    {
        return $this->host->export($columns);
    }

    public function import(Columns $columns): ?Importer
    {
        return $this->isReadOnly ? null : $this->host->import($columns);
    }

    public function recordTitle(Columns $columns): ?Column
    {
        return $this->registered->manager->resolveRecordTitle($this->model) ?? $this->related->recordTitle($columns);
    }

    public function recordTitleUsing(Model $record): ?string
    {
        return $this->registered->manager->resolveRecordTitle($this->model) === null ? $this->related->recordTitleUsing($record) : null;
    }

    public function version(Columns $columns): ?Column
    {
        return $this->related->version($columns);
    }

    public function hasVersionCheck(): bool
    {
        return $this->related->hasVersionCheck();
    }

    public function formLocked(Model $record): ?string
    {
        return $this->related->formLocked($record);
    }

    public function hasActivityLog(): bool
    {
        return $this->related->hasActivityLog();
    }

    public function tenantOwnershipRelationship(Columns $columns): ?Relation
    {
        return $this->related->resolveTenantOwnershipRelationship();
    }

    public function isScopedToTenant(): bool
    {
        return $this->related->isScopedToTenant();
    }

    public function slug(): string
    {
        return $this->related->slug();
    }

    public function cluster(): ?string
    {
        return $this->related->cluster();
    }

    public function modelLabel(): string
    {
        return $this->related->modelLabel();
    }

    public function pluralModelLabel(): string
    {
        return $this->related->pluralModelLabel();
    }

    public function navigationLabel(): string
    {
        return $this->related->navigationLabel();
    }

    /** A nested resource keeps its word on its parent's pages. A manager of the host's creates where its header offers it. */
    public function hasCreatePage(): bool
    {
        return ! $this->isNested() || $this->related->hasCreatePage();
    }

    /** As a nested resource says of its own. A manager of the host's edits where its rows offer it. */
    public function hasEditPage(): bool
    {
        return ! $this->isNested() || $this->related->hasEditPage();
    }

    /** Its records open in modals over the owner's page. */
    public function isSimple(): bool
    {
        return true;
    }

    public function query(Builder $query): Builder
    {
        $query = Conditions::grouped($this->related->query($query));
        $relation = $this->relation();
        $related = Conditions::grouped($relation->getQuery());
        $isPlain = $relation instanceof HasOneOrMany && $related->getQuery()->joins === null && $related->getQuery()->limit === null;
        if ($isPlain) {
            // On the row itself, which a write locks.
            return Conditions::grouped($query->mergeConstraintsFrom($related));
        }
        $key = $query->getModel()->getQualifiedKeyName();

        return $query->whereIn($key, $related->select($key)->toBase()->reorder());
    }

    public function mutateBeforeFill(Model $record, array $attributes): array
    {
        return $this->host->mutateBeforeFill($record, $attributes);
    }

    public function mutateBeforeCreate(array $attributes): array
    {
        return $this->host->mutateBeforeCreate($attributes);
    }

    public function mutateBeforeSave(Model $record, array $attributes): array
    {
        return $this->host->mutateBeforeSave($record, $attributes);
    }

    public function beforeCreate(Model $record): void
    {
        $this->host->beforeCreate($record);
    }

    public function createRecord(Model $record, #[SensitiveParameter] array $inputs): Model
    {
        return $this->host->createRecord($record, $inputs);
    }

    public function afterCreate(Model $record): void
    {
        $this->host->afterCreate($record);
    }

    public function beforeSave(Model $record): void
    {
        $this->host->beforeSave($record);
    }

    public function saveRecord(Model $record, #[SensitiveParameter] array $inputs): void
    {
        $this->host->saveRecord($record, $inputs);
    }

    public function afterSave(Model $record): void
    {
        $this->host->afterSave($record);
    }

    public function onInputs(Model $record, #[SensitiveParameter] array $inputs): void
    {
        $this->host->onInputs($record, $inputs);
    }

    public function beforeDelete(Model $record): void
    {
        $this->host->beforeDelete($record);
    }

    /** As the related resource does, unless the manager has a delete of its own. */
    public function deleteRecord(Model $record): bool
    {
        return $this->registered->overrides('deleteRecord') ? $this->host->deleteRecord($record) : $this->related->deleteRecord($record);
    }

    public function afterDelete(Model $record): void
    {
        $this->host->afterDelete($record);
    }

    /** The trash is the related resource's. */
    public function beforeRestore(Model $record): void
    {
        $this->related->beforeRestore($record);
    }

    public function afterRestore(Model $record): void
    {
        $this->related->afterRestore($record);
    }

    public function beforeForceDelete(Model $record): void
    {
        $this->related->beforeForceDelete($record);
    }

    public function afterForceDelete(Model $record): void
    {
        $this->related->afterForceDelete($record);
    }

    public function createdNotification(Model $record, Notification $notification): ?Notification
    {
        return $this->host->createdNotification($record, $notification);
    }

    public function savedNotification(Model $record, Notification $notification): ?Notification
    {
        return $this->host->savedNotification($record, $notification);
    }

    /** Whether it is a nested resource's own list, whose form the routes of that resource serve too. */
    public function isNested(): bool
    {
        return $this->registered->isNested();
    }

    /**
     * The resource whose View page the manager's View shows: one with an infolist, or any for a manager without a form.
     * The fields of a join row are in the manager's form alone, and the URLs of a resource nested under another name a
     * parent that the manager doesn't know.
     *
     * @return \Halogen\Resource<Model>|null
     */
    public function viewedResource(): ?Resource
    {
        if ($this->related->parentResource() !== null && $this->related->parentRecord() === null) {
            return null;
        }
        $hasInfolist = $this->related->resolveInfolist() !== null && $this->registered->manager->joinRowForm() === null;

        return $hasInfolist || $this->resolveForm()->fields === [] ? $this->related : null;
    }

    /** @return EloquentRelation<Model, Model, *> */
    public function relation(): EloquentRelation
    {
        return $this->registered->of($this->owner);
    }

    /** With what the relation gives each of its records, short of its link to the owner. */
    public function newRecord(): Model
    {
        return $this->relation()->getQuery()->newModelInstance();
    }

    /**
     * The columns that link a record to the owner, or none where a join table does.
     *
     * @return array<string, mixed>
     */
    public function foreignKey(): array
    {
        $relation = $this->relation();

        return $relation instanceof HasMany || $relation instanceof MorphMany
            ? [$relation->getForeignKeyName() => $relation->getParentKey(), ...($relation instanceof MorphOneOrMany ? [$relation->getMorphType() => $relation->getMorphClass()] : [])]
            : [];
    }

    /** @return BelongsToMany<Model, Model>|null */
    public function join(): ?BelongsToMany
    {
        $relation = $this->relation();

        /** @var BelongsToMany<Model, Model>|null */
        return $relation instanceof BelongsToMany ? $relation : null;
    }

    /**
     * Whether the manager offers the built-in action, on the record where it runs on one.
     *
     * @param  class-string<BuiltinAction>  $action
     */
    public function offers(string $action, ?Model $record): bool
    {
        $visible = fn (BuiltinAction $offered): bool => $offered->visible === null || ($record === null ? ($offered->visible)() : ($offered->visible)($record)) === true;

        return array_any(
            ActionGroup::within($action === CreateAction::class ? $this->indexHeaderActions() : $this->resolveTable()->recordActions, BuiltinAction::class),
            fn (BuiltinAction $offered): bool => $offered instanceof $action && $visible($offered),
        );
    }

    /** The records that a link may choose. */
    public function linkable(LinkAction $action): OfferedRecords
    {
        $title = $this->resolveRecordTitle()?->name() ?? throw new LogicException($this->registered->manager::class.' picks records that have no title.');

        return new OfferedRecords($this->model, $this->join()?->getRelatedKeyName() ?? $this->relation()->getRelated()->getKeyName(), $title, $action->settings($this->unlinked()));
    }

    /** @return list<Field> What the modal of a link takes: the records, and what the rows of the join table hold. */
    public function linkFields(LinkAction $action): array
    {
        // Without its owner, as the boot check builds it, nothing is linked.
        return $this->owner->exists
            ? [RecordsSelect::of($this->linkable($action), $this->pluralModelLabel(), $action->isPreloaded), ...($this->join() === null ? [] : $this->registered->manager->joinRowForm()->fields ?? [])]
            : [];
    }

    /** The row of the join table that links the record to the owner. */
    public function joinRow(Model $record, bool $isLocked = false): ?Pivot
    {
        $join = $this->join();
        $key = $record->getAttribute((string) $join?->getRelatedKeyName());
        if ($join === null || ! $record->exists || $key === null) {
            return null;
        }
        $row = $join->newPivotQuery()->where($join->getQualifiedRelatedPivotKeyName(), $key)->when($isLocked, fn ($query) => $query->lockForUpdate())->first();

        return $row === null ? null : $join->newExistingPivot((array) $row);
    }

    /**
     * Reads the rows of the join table for the columns that show them.
     *
     * @param  list<Model>  $records
     */
    public function loadJoinRows(array $records): void
    {
        $join = $this->join();
        if ($join === null || $records === [] || ! array_any($this->resolveTable()->columns, fn ($column): bool => self::isOfJoinRow($column->column))) {
            return;
        }
        $keys = array_map(fn (Model $record): mixed => $record->getAttribute($join->getRelatedKeyName()), $records);
        $rows = $join->newPivotQuery()->whereIn($join->getQualifiedRelatedPivotKeyName(), $keys)->get()->keyBy($join->getRelatedPivotKeyName());
        foreach ($records as $at => $record) {
            $key = $keys[$at];
            $record->setRelation('pivot', $join->newExistingPivot((array) (is_scalar($key) ? $rows->get((string) $key) : null)));
        }
    }

    public static function isOfJoinRow(mixed $column): bool
    {
        return $column instanceof Column && is_a($column->model(), Pivot::class, true);
    }

    /** @return Closure(Builder<Model>): Builder<Model> */
    private function unlinked(): Closure
    {
        return function (Builder $query): Builder {
            $join = $this->join();
            if ($join !== null) {
                return $query->whereNotIn($query->qualifyColumn($join->getRelatedKeyName()), $join->newPivotQuery()->select($join->getQualifiedRelatedPivotKeyName()));
            }

            return $query->where(function (Builder $query): void {
                foreach ($this->foreignKey() as $column => $value) {
                    $query->orWhereNull($query->qualifyColumn($column))->orWhere($query->qualifyColumn($column), '!=', $value);
                }
            });
        };
    }
}
