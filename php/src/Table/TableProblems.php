<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Action\InputClass;
use Halogen\Authorization\AbilityProblems;
use Halogen\Broadcasting\Channels;
use Halogen\DeclarationCheck;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Files\HoldsFiles;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\ListField;
use Halogen\Form\OptionSettings;
use Halogen\Form\TreeSelect;
use Halogen\Http\ListSearch;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Schema\SearchMode;
use Illuminate\Contracts\Broadcasting\ShouldBroadcast;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Database\Eloquent\Relations\Relation as EloquentRelation;
use Illuminate\Support\Str;
use Inertia\LiveProp;
use LogicException;
use ReflectionMethod;
use TypeError;

/**
 * A list: its columns, filters, sorts and what it writes itself.
 *
 * @internal
 */
final readonly class TableProblems
{
    public function __construct(private DeclarationCheck $check) {}

    /** @param \Halogen\Resource<Model> $resource */
    public function list(Resource $resource): void
    {
        try {
            $table = $resource->resolveTable();
        } catch (TypeError) {
            return;
        }
        $at = DeclarationCheck::at($resource).'::table()';
        $this->check->colors($at, $table);
        $names = array_map(fn (Filter $filter): string => $filter->name, $table->filters);
        foreach (array_unique(array_diff_key($names, array_unique($names))) as $name) {
            $this->check->problems[] = "{$at}: two filters are [{$name}]. Give one a name() of its own.";
        }
        $names = array_map(fn (Column $column): string => $column->name(), $table->columns);
        foreach (array_unique(array_diff_key($names, array_unique($names))) as $name) {
            $this->check->problems[] = "{$at}: two columns are [{$name}].";
        }
        array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$at}: {$problem}", $table->problems()));
        if ($table->expansion !== null) {
            $this->check->entries->entries("{$at}: expand()", $resource, $table->expansion, isModal: true);
        }
        if ($table->emptyState !== null) {
            $this->check->components[] = [$at, $table->emptyState->component, false, $table->emptyStateProps];
        }
        if ($table->readOnlyAbility !== null) {
            $this->check->abilities->itemAbility("{$at}: readOnlyFor()", $resource, $table->readOnlyAbility);
        }
        if (! $resource->hasTrash() && array_any($table->filters, fn (Filter $filter): bool => $filter instanceof TrashedFilter)) {
            $this->check->problems[] = "{$at}: TrashedFilter ".$this->check->actions->withoutTrash($resource);
        }
        if (! $resource instanceof ManagedResource && ! $resource->hasTrash() && self::declares($resource, ['beforeRestore', 'afterRestore', 'beforeForceDelete', 'afterForceDelete'])) {
            $this->check->problems[] = DeclarationCheck::at($resource).' has a hook of its trash, but keeps none: use SoftDeletes on the model, or drop beforeRestore(), afterRestore(), beforeForceDelete() and afterForceDelete().';
        }
        foreach ($table->defaultSort as $level) {
            if ($level->column === null) {
                if ($table->pagination->isByCursor()) {
                    $this->check->problems[] = "{$at}: defaultSort() [{$level->name}] can't order a list that pages by cursor, which orders by its columns. Sort by a column, or number the pages.";
                } elseif (in_array($level->name, $names, true)) {
                    $this->check->problems[] = "{$at}: defaultSort() [{$level->name}] has the name of a column.";
                }
            } elseif (! $level->column instanceof Aggregate) {
                $this->named($resource, "{$at}: defaultSort()", $level->column);
            } elseif (! array_any($table->columns, fn (Column $column): bool => $column->column instanceof Aggregate && $column->name() === $level->column->name())) {
                $this->check->problems[] = "{$at}: defaultSort() orders by [{$level->column->name()}], which no column of the list shows. Add a TextColumn::{$level->column->function->value}().";
            }
        }
        foreach ($table->filters as $filter) {
            $this->fieldsFilter($resource, "{$at}: ".class_basename($filter)." [{$filter->name}]", $filter);
            $this->ability($resource, "{$at}: ".class_basename($filter)." [{$filter->name}]", $filter->ability);
        }
        foreach ($table->searchable as $column) {
            $this->named($resource, "{$at}: searchable()", $column, isSearched: true);
        }
        if ($table->searchMode === SearchMode::FullText) {
            $this->fullText($at, $resource, $table);
        }
        foreach ($table->groups as $group) {
            $name = "{$at}: the group [{$group->name()}]";
            array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$name} {$problem}.", $group->problems()));
            $this->named($resource, $name, $group->column);
            if ($table->pagination->isByCursor() && ($group->column instanceof RelatedColumn || $group->values() !== null || $this->check->columns->isNullable($group->column->holder(), $group->column->name()))) {
                $this->check->problems[] = "{$name} can't order a list that pages by cursor, which orders by its own columns that never hold null, without labels().";
            }
        }
        foreach ($table->tabs as $tab) {
            $this->ability($resource, "{$at}: the tab [{$tab->name}]", $tab->ability);
            foreach ($tab->filters as [$column]) {
                $this->named($resource, "{$at}: the tab [{$tab->name}]", $column);
            }
        }
        if ($table->pagination->isByCursor()) {
            $this->cursor($at, $resource, $table);
        }
        $follows = array_keys(array_filter(['autoRefresh()' => $table->refreshesAlone, 'liveOnChannel()' => $table->liveEvents !== []]));
        if (! $resource instanceof ManagedResource && $this->check->panel?->renderer !== null && ! $this->check->panel->isBroadcasting) {
            foreach ($follows as $setter) {
                $this->check->problems[] = "{$at}: {$setter} follows the panel's broadcasts: add broadcasting() to the [{$this->check->panel->id}] panel.";
            }
        }
        foreach ($table->liveEvents as [$event, $channel]) {
            $this->liveEvent("{$at}: liveOnChannel()", $event, $channel);
        }
        $this->writes($at, $resource, $table);
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function ability(Resource $resource, string $at, ?string $ability): void
    {
        if ($ability !== null) {
            $this->check->abilities->ability($at, AbilityProblems::gated($resource), $ability, takesRecord: false);
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function fullText(string $at, Resource $resource, Table $table): void
    {
        $indexed = ListSearch::indexed([...array_merge(...array_map(fn (Column $column): array => $column->isInListSearch ? $column->searchColumns() : [], $table->columns)), ...$table->searchable]);
        if ($indexed === []) {
            $this->check->problems[] = "{$at}: searchMode(SearchMode::FullText) has no index to read. Make a text column searchable.";
        }
        $model = new ($resource->model());
        if (! Dialect::losesNulls($model)) {
            return;
        }
        if ($table->searchVector !== null) {
            $this->named($resource, "{$at}: searchVector()", $table->searchVector);

            return;
        }
        $nullable = array_filter($indexed, fn (string $name): bool => $this->check->columns->isNullable($model, $name));
        if ($nullable !== []) {
            $this->check->problems[] = "{$at}: a full-text search never finds a record whose [".implode(', ', $nullable).'] is null. Give the column a default, or keep the words in a searchVector().';
        }
    }

    /**
     * What the list itself writes, each through the form's field of its column.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function writes(string $at, Resource $resource, Table $table): void
    {
        $written = [];
        foreach ($table->columns as $column) {
            if ($column instanceof EditableColumn && $column->column instanceof ModelColumn) {
                $written[] = [class_basename($column), $column->name(), $column instanceof SelectColumn && $column->relation() !== null];
            }
        }
        if ($table->board !== null) {
            $written[] = ['the board', $table->board->column->name(), $table->board->title !== null];
            $this->named($resource, "{$at}: the board", $table->board->column);
            array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$at}: the board {$problem}", $table->board->problems()));
        }
        foreach ($table->calendar?->columns() ?? [] as $column) {
            $this->named($resource, "{$at}: the calendar", $column);
        }
        foreach ($table->calendar?->moved() ?? [] as $column) {
            $written[] = ['the calendar', $column->name(), false];
        }
        array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$at}: the calendar {$problem}.", $table->calendar?->problems() ?? []));
        if ($table->position !== null) {
            $this->named($resource, "{$at}: reorderable()", $table->position);
            $this->check->abilities->ability("{$at}: reorderable()", $resource->model(), 'reorder', false);
            if ($resource->lens() !== null) {
                $this->check->problems[] = "{$at}: reorderable() needs every record of the resource, and a lens has some of them. Reorder them in the resource's own table.";
            }
        } elseif ($resource->lens() === null && self::declares($resource, ['beforeReorder', 'afterReorder'])) {
            $this->check->problems[] = DeclarationCheck::at($resource)." has a reorder hook, but its table isn't reorderable: make it reorderable(), or drop beforeReorder() and afterReorder().";
        }
        $tree = $table->nesting();
        if ($tree !== null) {
            $this->tree($at, $resource, $table, $tree);
        }
        if ($resource instanceof ManagedResource) {
            if (! $resource->isNested() && ($written !== [] || $table->position !== null)) {
                $this->check->problems[] = "{$at}: a relation manager has no cell that writes, no board, no calendar and no order of its own. Edit its records with an action.";
            }

            return;
        }
        foreach ($written as [$what, $name, $choosesRecords]) {
            $field = array_find($resource->resolveForm()->fields, fn (Field $field): bool => $field->name() === $name && $field->writesOn(Operation::Edit));
            if ($field === null) {
                $this->check->problems[] = "{$at}: {$what} writes [{$name}] through the form's field of that column, which the form needs on the edit page.";
            } elseif ($choosesRecords && ! ($field instanceof ChoosesRecords && $field->relatedRecords() !== null)) {
                $this->check->problems[] = "{$at}: {$what} chooses a related record for [{$name}], and the form's field doesn't.";
            }
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function tree(string $at, Resource $resource, Table $table, Tree $tree): void
    {
        $this->named($resource, "{$at}: tree()", $tree->column());
        if ($resource->lens() !== null || $resource instanceof ManagedResource && ! $resource->isNested()) {
            $this->check->problems[] = "{$at}: tree() needs every record of the resource, and a lens and a relation manager have some of them. Show the tree in the resource's own table.";

            return;
        }
        $isChosen = fn (Field $field): bool => $field instanceof TreeSelect && $field->name() === $tree->parent && $field->relatedRecords()->settings->ignoresRecord && $field->writesOn(Operation::Edit);
        if ($table->position !== null && ! array_any($resource->resolveForm()->fields, $isChosen)) {
            $this->check->problems[] = "{$at}: a move in the tree writes [{$tree->parent}] through the form's field of that column. Add TreeSelect::relationship() with ignoreRecord() to the form.";
        }
    }

    private function liveEvent(string $at, string $event, string $channel): void
    {
        if (! is_a($event, ShouldBroadcast::class, true)) {
            $this->check->problems[] = "{$at} follows [{$event}], which isn't an event that broadcasts. Implement ".ShouldBroadcast::class.' on it.';

            return;
        }
        try {
            (new LiveProp(null, $event, $channel))->liveListeners();
        } catch (LogicException $error) {
            $this->check->problems[] = "{$at}: {$error->getMessage()}";
        }
        $problem = Channels::problem($channel, $this->check->tenants !== null);
        if ($problem !== null) {
            $this->check->problems[] = "{$at}: {$problem}";
        }
    }

    /**
     * A column that a list's setters name beside those that it shows.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>  $column
     */
    public function named(Resource $resource, string $at, ModelColumn|RelatedColumn $column, bool $isSearched = false): void
    {
        $at .= $column instanceof RelatedColumn ? " [{$column->relation()}.{$column->name()}]" : " [{$column->name()}]";
        if ($column->model() !== $resource->model()) {
            $this->check->problems[] = "{$at} names a column of {$column->model()}, but the resource's model is {$resource->model()}. Take it from the method's argument.";

            return;
        }
        $holder = $column instanceof RelatedColumn ? $this->check->columns->related($at, $column) : $column->holder();
        if ($holder === null) {
            return;
        }
        if ($column instanceof RelatedColumn && $isSearched && is_a((string) $column->relationType(), MorphTo::class, true)) {
            $this->check->problems[] = "{$at} can't be searched, since {$column->relation()}() is a MorphTo.";
        }
        if ($column instanceof RelatedColumn && ! $isSearched && ! $this->check->columns->isToOne($column->relationType())) {
            $this->check->problems[] = "{$at} can't order the list, since {$column->relation()}() is a ".class_basename((string) $column->relationType()).'.';
        }
        if ($column instanceof RelatedColumn) {
            $this->check->columns->reach($at, $holder, new ($column->model()));
        }
        // A search may look in one text of a JSON column, at Laravel's path to it.
        $name = $isSearched ? Str::before($column->name(), '->') : $column->name();
        $column instanceof RelatedColumn && $isSearched
            ? $this->check->columns->relatedColumn($at, $holder, $name, $name === $column->name() ? [ValueKind::Text, ValueKind::Number, ValueKind::Boolean, ValueKind::Date] : ValueKind::cases())
            : $this->check->columns->column($at, $holder, $name, ValueKind::cases());
        if (in_array($name, $holder->getHidden(), true)) {
            $this->check->problems[] = "{$at} would tell what ".$holder::class.' hides. Name another column, or take it off `$hidden`.';
        }
    }

    /**
     * The next page starts after the values of the last row, and nothing comes after a null. A related record that a scope
     * hides reads as one.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function cursor(string $at, Resource $resource, Table $table): void
    {
        $hidden = $this->check->tenants === null || $resource->isScopedToTenant() ? [] : array_filter($this->check->declared, fn (Resource $one): bool => $one->isScopedToTenant());
        $scoped = array_map(fn (Resource $one): string => $one->model(), $hidden);
        $sorts = ['defaultSort()' => array_filter(array_map(fn (Sort $level) => $level->column, $table->defaultSort))];
        foreach ($table->columns as $column) {
            $sorts += ["[{$column->name()}]" => $column->sortColumns()];
        }
        $translated = array_map(fn (Column $column): string => $column->name(), array_filter($table->columns, fn (Column $column): bool => $column instanceof TextColumn && $column->isTranslatable));
        foreach ($sorts as $place => $columns) {
            foreach ($columns as $column) {
                $isRelated = $column instanceof RelatedColumn;
                if ($column instanceof Aggregate || $isRelated && ! $this->check->columns->isBelongsTo($column->relationType())) {
                    $this->check->problems[] = "{$at}: {$place} can't sort a list that pages by cursor, which orders by its own columns and those of a BelongsTo.";
                } elseif ($isRelated && (in_array($column->holder()::class, $scoped, true) || $column->holder()->getGlobalScopes() !== [])
                    || ! $isRelated && in_array($column->name(), $translated, true) || $isRelated && $this->check->columns->isTranslated($column->holder(), $column->name()) || $this->check->columns->isNullable($column->holder(), $column->name()) || $isRelated && $this->check->columns->isNullable(new ($column->model()), $column->belongsTo()->getForeignKeyName())) {
                    $this->check->problems[] = "{$at}: {$place} may hold null, which a list that pages by cursor can't sort by.";
                }
            }
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function tableColumn(Resource $resource, string $at, Column $column): void
    {
        $this->check->drawn($at, [$column]);
        array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}", $column->problems()));
        if ($column->column instanceof Computed) {
            foreach ($column->sortColumns() as $sorted) {
                if (! $sorted instanceof Aggregate) {
                    $this->named($resource, "{$at}: sortableBy()", $sorted);
                }
            }
            foreach ($column->searchColumns() as $searched) {
                $this->named($resource, "{$at}: searchableBy()", $searched, isSearched: true);
            }
        } elseif ($column->column instanceof RelatedColumn && $column->column->relationType() !== null && [...$column->sortColumns(), ...$column->searchColumns()] !== []) {
            $this->check->columns->reach($at, $column->column->holder(), new ($column->column->model()));
        }
        if ($column instanceof TextColumn && $column->linksToRelated && $column->column instanceof RelatedColumn && $this->check->resourceOf($column->column->holder()::class) === null) {
            $this->check->problems[] = $this->check->unlisted($at, $column->column->holder()::class);
        }
        if ($column instanceof TextColumn) {
            $this->check->entries->peek($at, $column->column, $column->peeks, $column->peeked);
        }
        if ($column instanceof ProgressColumn && $column->maximum instanceof ModelColumn) {
            $this->check->columns->maximum("{$at}: max()", $resource->model(), $column->maximum);
        }
        $source = $column->column;
        foreach ($column->summarizers as $summarizer) {
            if (! $source instanceof ModelColumn) {
                break;
            }
            $of = "{$at}: its {$summarizer->key()} summary";
            array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$of} {$problem}", $summarizer->problems()));
            $this->check->columns->column($of, $source->holder(), $source->name(), $summarizer->accepts());
        }
        if ($column->description !== null) {
            $this->named($resource, "{$at}: description()", $column->description);
        }
        if ($column->ability !== null) {
            $this->check->abilities->itemAbility($at, $resource, $column->ability);
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function fieldsFilter(Resource $resource, string $at, Filter $filter): void
    {
        if ($filter instanceof CustomFilter) {
            $this->check->drawn($at, [$filter]);
        }
        foreach ($filter instanceof QueryBuilder ? $filter->offered() : [] as $constraint) {
            if ($constraint->column instanceof ModelColumn) {
                $this->named($resource, "{$at}: the constraint", $constraint->column);
            } elseif ($constraint->column->model() !== $resource->model()) {
                $this->check->problems[] = "{$at}: the constraint names a relation of {$constraint->column->model()}, but the resource's model is {$resource->model()}. Take it from the method's argument.";
            } else {
                $model = new ($resource->model());
                $relation = $model->{$constraint->column->name()}();
                assert($relation instanceof EloquentRelation);
                $this->check->columns->reach("{$at}: the constraint [{$constraint->column->name()}]", $relation->getRelated(), $model);
            }
        }
        if (! $filter instanceof FormFilter) {
            return;
        }
        $form = $filter->form();
        $this->check->forms->form($at, $resource, $form, isPage: false, isModal: true);
        foreach ($form->fields as $field) {
            $of = "{$at}: ".DeclarationCheck::kindOf($field)." [{$field->name()}]";
            $this->check->fields->input($resource, $of, $filter->inputClass(), $form->fields, $field);
            if ($field instanceof HoldsFiles || $field instanceof ListField || $field->isWriteOnly() || $field->afterStateUpdated !== null) {
                $this->check->problems[] = "{$of} asks the server as the user fills it in, and a filter has only its own values.";
            }
            if (array_any(OptionSettings::of($field), fn (OptionSettings $settings): bool => $settings->opensModal())) {
                $this->check->problems[] = "{$of} opens a form or a table of its options, which a filter can't. Drop createOptionForm(), editOptionForm() and tableSelect().";
            }
        }
        array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$at}: {$problem}", InputClass::problems($filter->inputClass(), $form->fields)));
    }

    /**
     * A hook of a parent that several resources share runs for those that have what it needs.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $hooks
     */
    private static function declares(Resource $resource, array $hooks): bool
    {
        return array_any($hooks, fn (string $hook): bool => (new ReflectionMethod($resource, $hook))->getDeclaringClass()->getName() === $resource::class);
    }
}
