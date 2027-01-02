<?php

declare(strict_types=1);

namespace Halogen\Relations;

use Halogen\Action\ActionGroup;
use Halogen\Action\ActionKind;
use Halogen\Action\AssociateAction;
use Halogen\Action\AttachAction;
use Halogen\Action\BuiltinAction;
use Halogen\Action\CreateAction;
use Halogen\Action\DetachAction;
use Halogen\Action\DetachBulkAction;
use Halogen\Action\DissociateAction;
use Halogen\Action\DissociateBulkAction;
use Halogen\Action\Item;
use Halogen\Action\LinkAction;
use Halogen\DeclarationCheck;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\MisplacedColumn;
use Halogen\Files\HoldsFiles;
use Halogen\Form\Field;
use Halogen\Form\ListField;
use Halogen\Form\OptionSettings;
use Halogen\Form\RelatedRecord;
use Halogen\Form\RichEditor;
use Halogen\HookNames;
use Halogen\Resource;
use Halogen\ResourceProblems;
use Halogen\Table\Column;
use Illuminate\Contracts\Container\BindingResolutionException;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Database\Eloquent\Relations\HasManyThrough;
use Illuminate\Database\Eloquent\Relations\MorphMany;
use LogicException;
use TypeError;

/**
 * The relation managers of a resource, and what links their records.
 *
 * @internal
 */
final readonly class ManagerProblems
{
    public function __construct(private DeclarationCheck $check) {}

    /** @param \Halogen\Resource<Model> $resource */
    public function managers(Resource $resource): void
    {
        $at = DeclarationCheck::at($resource);
        try {
            $registered = $this->check->relationManagers->of($resource);
        } catch (LogicException|TypeError|BindingResolutionException $error) {
            $this->check->problems[] = "{$at}: ".MisplacedColumn::reason($error, $resource);

            return;
        }
        $names = array_map(fn (RegisteredManager $one): string => $one->name, $registered);
        foreach (array_unique(array_diff_key($names, array_unique($names))) as $name) {
            $this->check->problems[] = "{$at}: two relation managers are of [{$name}]. Keep one.";
        }
        foreach (array_intersect_key($registered, array_unique($names)) as $one) {
            $this->manager($resource, $one);
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function manager(Resource $resource, RegisteredManager $registered): void
    {
        $at = $registered->declaredClass();
        array_push($this->check->problems, ...HookNames::problems($registered->manager));
        $relationship = $registered->manager->resolveRelationship($registered->owner);
        if ($relationship->model() !== $resource->model()) {
            $this->check->problems[] = "{$at} names a relation of {$relationship->model()}, but the resource's model is {$resource->model()}. Take it from the method's argument.";

            return;
        }
        if (! array_any([HasMany::class, MorphMany::class, BelongsToMany::class, HasManyThrough::class], fn (string $kind): bool => is_a($relationship->relationType(), $kind, true))) {
            $this->check->problems[] = "{$at} needs a HasMany, MorphMany, BelongsToMany, MorphToMany or HasManyThrough relation, and {$registered->relation}() is a ".class_basename($relationship->relationType()).'.';

            return;
        }
        $related = $this->check->resourceOf($registered->related());
        if ($related === null) {
            $this->check->problems[] = $this->check->unlisted($at, $registered->related());

            return;
        }
        if ($registered->isPage && in_array($registered->slug(), ResourceProblems::RECORD_SEGMENTS, true)) {
            $this->check->problems[] = "{$at} has the page [{$registered->slug()}], which the panel has. Rename the relation.";
        }
        if ($registered->manager instanceof NestedManager && $related::class !== $registered->manager->nested::class) {
            $this->check->problems[] = DeclarationCheck::at($resource)."::relationManagers() lists {$at}, and the panel's resource of {$related->model()} is ".$related::class.'. List that one.';

            return;
        }
        $managed = $this->check->relationManagers->bind($resource, $registered, new ($registered->owner), 'update', related: $related);
        $served = $this->check->served;
        $this->check->served = $served === null || $related->recordStore() !== null ? null : $managed;
        if ($this->check->fields->each($managed, 'form', fn (): array => $managed->resolveForm()->fields)) {
            $this->check->forms->form("{$at}::form()", $managed, $managed->resolveForm());
        }
        $this->check->fields->each($managed, 'table', fn (): array => [...($table = $managed->resolveTable())->columns, ...$table->filters]);
        $this->check->tables->list($managed);
        $this->check->actions->actions($managed);
        $this->check->resources->transfers($managed);
        $this->joinRow($at, $managed);
        $this->check->served = $served;
        $this->headerActions($resource, $managed);
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function headerActions(Resource $resource, ManagedResource $managed): void
    {
        $at = $managed->registered->declaredClass().'::headerActions()';
        if (array_any($managed->registered->headerActions(), fn (Item|string $item): bool => $item instanceof ActionGroup)) {
            $this->check->problems[] = "{$at} has a group, which has no place over a manager's table. List its actions one by one.";
        }
        try {
            $actions = $this->check->boundActions->ofOwner($managed)->all();
        } catch (LogicException|TypeError|BindingResolutionException $error) {
            $this->check->problems[] = "{$at}: ".MisplacedColumn::reason($error, $resource);

            return;
        }
        $names = array_map(fn (BuiltinAction $action): string => $action->builtin(), array_filter($managed->registered->headerActions(), fn (Item|string $item): bool => $item instanceof BuiltinAction));
        foreach ($actions as $action) {
            $this->check->actions->action($resource, "{$at}: [{$action->name}]", $action, in_array($action->kind, [ActionKind::Record, ActionKind::Url], true));
            if (in_array($action->name, $names, true)) {
                $this->check->problems[] = "{$at}: two actions are [{$action->name}]. Give one a name() of its own.";
            }
            $names[] = $action->name;
        }
        $this->check->actions->keys("{$at}: the manager's", $actions, []);
    }

    private function joinRow(string $at, ManagedResource $resource): void
    {
        $join = $resource->join();
        $form = $resource->registered->manager->joinRowForm();
        if ($join === null) {
            if ($form !== null) {
                $this->check->problems[] = "{$at}::joinRowForm(): {$resource->registered->relation}() has no join table.";
            }

            return;
        }
        $pivot = $join->getPivotClass();
        if ($form !== null) {
            $this->check->forms->form("{$at}::joinRowForm()", $resource, $form, isModal: true);
            if (array_any($resource->resolveForm()->fields, fn (Field $field): bool => $field->name() === RelatedRecord::JOIN_ROW)) {
                $this->check->problems[] = "{$at}::form(): [".RelatedRecord::JOIN_ROW.'] is where the form edits the row of the join table. Rename the field.';
            }
        }
        foreach ($form->fields ?? [] as $field) {
            if (array_any(OptionSettings::of($field), fn (OptionSettings $settings): bool => $settings->opensTable)) {
                $this->check->problems[] = "{$at}::joinRowForm(): [{$field->name()}] opens a table of its options, which only a field of the form itself does. Drop tableSelect().";
            }
            if ($field->related !== null || $field instanceof ListField || $field instanceof RichEditor || $field instanceof HoldsFiles && $field->takesFiles()) {
                $this->check->problems[] = "{$at}::joinRowForm(): [{$field->name()}] is a ".class_basename($field).', which only a record\'s own form takes.';
            } elseif ($field->column->model() !== $pivot) {
                $this->check->problems[] = "{$at}::joinRowForm(): [{$field->name()}] names a column of {$field->column->model()}, but the relation's join rows are {$pivot}. Name their model with using().";
            } elseif (! $field->isInput()) {
                $row = new $pivot;
                $row->setTable($join->getTable());
                $this->check->columns->column("{$at}::joinRowForm(): [{$field->name()}]", $row, $field->name(), $field->accepts());
            }
        }
    }

    public function joinRowColumn(ManagedResource $resource, string $at, Column $column): void
    {
        $join = $resource->join();
        $model = new ($resource->model());
        $source = $column->column;
        if (! $source instanceof ModelColumn || $source->model() !== $join?->getPivotClass()) {
            $this->check->problems[] = "{$at} names a column of a join row that {$resource->registered->relation}() isn't using().";

            return;
        }
        $row = $source->holder();
        $row->setTable($join->getTable());
        $this->check->columns->column($at, $row, $source->name(), $column->accepts());
        if ($column->isSortable || $column->isSearchable) {
            $this->check->problems[] = "{$at} is of the join row, which the list neither sorts by nor searches.";
        }
        if ($column->summarizers !== []) {
            $this->check->problems[] = "{$at} is of the join row, which has no summaries.";
        }
        if (in_array($source->name(), [$model->getKeyName(), $model->getRouteKeyName()], true)) {
            $this->check->problems[] = "{$at} has the name of the related record's key.";
        }
        $this->check->tables->tableColumn($resource, $at, $column);
    }

    public function link(string $at, ManagedResource $resource, BuiltinAction $action): void
    {
        $relation = $resource->relation();
        $method = $resource->registered->relation;
        $kind = class_basename($relation);
        $needs = match (true) {
            $action instanceof AttachAction, $action instanceof DetachAction, $action instanceof DetachBulkAction => $resource->join() !== null ? null : 'a join table',
            $action instanceof AssociateAction, $action instanceof DissociateAction, $action instanceof DissociateBulkAction => $resource->foreignKey() !== [] ? null : 'a HasMany or a MorphMany',
            $action instanceof CreateAction => $relation instanceof HasManyThrough && $action->write === null && ! $resource->registered->overrides('createRecord') ? 'a createRecord() on the manager or createUsing() on the button, which write what no relation links,' : null,
            default => null,
        };
        if ($needs !== null) {
            $this->check->problems[] = "{$at} needs {$needs}, and {$method}() is a {$kind}.";

            return;
        }
        if ($action instanceof LinkAction) {
            if ($resource->resolveRecordTitle() === null) {
                $this->check->problems[] = "{$at} picks records by their title, and neither recordTitle() of the manager nor of ".$resource->related::class.' names one.';
            }
            foreach ($action->searched() as $column) {
                $this->check->tables->named($resource, "{$at}: searchColumns()", $column, isSearched: true);
            }
        }
        if ($action instanceof DissociateAction || $action instanceof DissociateBulkAction) {
            foreach (array_keys($resource->foreignKey()) as $column) {
                if ($this->check->readsTables && ! $this->check->columns->isNullable(new ($resource->model()), $column)) {
                    $this->check->problems[] = "{$at} empties [{$column}], which holds no null.";
                }
            }
        }
    }
}
