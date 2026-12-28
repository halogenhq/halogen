<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\DeclarationCheck;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Files\HoldsFiles;
use Halogen\Http\RecordForm;
use Halogen\Resource;
use Halogen\Schema\Expr;
use Halogen\Schema\Operation;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Database\Eloquent\Relations\HasOne;

/**
 * The items of a list, a layout's one related record, and the blocks of a rich editor.
 *
 * @internal
 */
final readonly class ItemProblems
{
    public function __construct(private DeclarationCheck $check) {}

    /** @param \Halogen\Resource<Model> $resource */
    public function items(string $at, Resource $resource, ListField $list): void
    {
        $isRelated = $list instanceof RelatedRecord || $list instanceof Repeater && ! $list->isJson() && ! $list->isJoinTable;
        $model = $list->itemForms()[0]->class;
        $related = $isRelated ? (is_a($model, Model::class, true) ? $this->check->resourceOf($model) : null) : $resource;
        if ($related === null) {
            return;
        }
        if ($list instanceof Repeater && $list->isJoinTable && $list->relation !== null) {
            $relation = self::joinTable($list->relation);
            if ($relation->getPivotClass() !== $model) {
                $this->check->problems[] = "{$at}: the rows of {$list->relation->relation()}() are of {$relation->getPivotClass()}, and the repeater reads {$model}. Name it with the relation's `using()`.";

                return;
            }
        }
        foreach ($list->itemForms() as $item) {
            $here = $item->block === null ? $at : "{$at} [{$item->block}]";
            foreach (array_filter($item->form->fields, fn (Field $field): bool => $field->isTranslatable()) as $field) {
                $this->check->problems[] = "{$here}: [{$field->name()}] is translatable(), which only a field of the form itself is.";
            }
            $this->check->forms->form($here, $related, $item->form, isItem: true);
            foreach ($item->form->fields as $field) {
                $of = "{$here}: ".DeclarationCheck::kindOf($field);
                if ($isRelated) {
                    $this->check->fields->item($related, $of, $field, $item->form->fields);
                    $refused = match (true) {
                        RecordForm::isCurrentPassword($field) => 'asks for the current password, which only the form itself does.',
                        $field->related !== null => 'keeps its value in a table of its own, which only a field of the form itself does.',
                        $field instanceof ChoosesRecords && $field->link() !== null => 'links several records, which only a field of the form itself does.',
                        $field instanceof ChoosesRecords && $field->relatedRecords()?->settings->ignoresRecord && $field->relatedRecords()->model === $related->model() => 'leaves out the record of the page, which isn\'t the one that it is of: drop `ignoreRecord()`.',
                        default => null,
                    };
                    if ($refused !== null) {
                        $this->check->problems[] = "{$of} [{$field->name()}] {$refused}";
                    }
                } elseif ($list instanceof Repeater && $list->isJoinTable) {
                    $this->joinField($of, $list, $item, $field);
                } elseif (! DeclarationCheck::isNamed($field)) {
                    $this->check->problems[] = "{$of} reads a relation, and an item in a column has none.";
                } else {
                    $this->itemField("{$of} [{$field->name()}]", $resource, $item, $field);
                }
            }
            if (is_a($item->class, Input::class, true)) {
                array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$here}: {$problem}", InputClass::problems($item->class, array_values(array_filter($item->form->fields, DeclarationCheck::isNamed(...))))));
            }
        }
        if ($isRelated && $list instanceof Repeater) {
            $this->relatedItems($at, $list);
        }
    }

    /**
     * What the one related record of a layout can't hold, beside what no item can.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>  $beside
     */
    public function relatedRecord(string $at, Resource $resource, RelatedRecord $record, array $beside): void
    {
        $relation = $record->relation === null ? null : (new ($record->relation->model()))->{$record->relation->relation()}();
        $form = $record->itemForms()[0]->form;
        foreach ($form->fields as $field) {
            $settings = $field instanceof ChoosesRecords ? $field->relatedRecords()?->settings : null;
            $refused = match (true) {
                $field->isDistinct => 'is `distinct()` among the items of a list, and one record is none.',
                $field instanceof MorphKey => 'chooses the model of its record too, which only a field of the form itself does.',
                $settings !== null && ($settings->createsOption || $settings->editsOption || $settings->opensTable) => 'opens a form or a table of its options, which only a field of the form itself does.',
                $relation instanceof HasOne && $field->name() === $relation->getForeignKeyName() => 'is the key that the relation sets. Remove the field.',
                default => null,
            };
            if ($refused !== null) {
                $this->check->problems[] = "{$at}: [{$field->name()}] {$refused}";
            }
        }
        if (array_any($form->layouts(), fn (Layout $layout): bool => $layout instanceof Step && $layout->afterValidation !== null)) {
            $this->check->problems[] = "{$at}: a step runs afterValidation(), which only the form's own wizard does.";
        }
        if ($relation instanceof HasOne && $relation->isOneOfMany()) {
            $this->check->problems[] = "{$at} picks its record among several: edit it in its own resource, or through a HasOne without ofMany().";
        }
        if (! $relation instanceof BelongsTo) {
            return;
        }
        $key = $relation->getForeignKeyName();
        if (array_any($beside, fn (Field $field): bool => DeclarationCheck::isNamed($field) && $field->name() === $key)) {
            $this->check->problems[] = "{$at} edits the related record, and a field writes [{$key}], which relates another. Keep one of the two.";
        }
        $column = ! $this->check->readsTables ? null : $this->check->columns->columnsOf(new ($resource->model()))[$key] ?? null;
        $base = $record->base();
        if ($column !== null && ! $column['nullable'] && (! $record->showsOn(Operation::Create) || $base->visibleWhen instanceof Expr || $base->hiddenWhen instanceof Expr || $record->abilitiesToSee() !== [])) {
            $this->check->problems[] = "{$at} may be hidden on the create page, and [{$key}] takes no null.";
        }
    }

    /** @param Repeater<*> $list */
    private function relatedItems(string $at, Repeater $list): void
    {
        $relation = $list->relation === null ? null : (new ($list->relation->model()))->{$list->relation->relation()}();
        assert($relation instanceof HasMany);
        $owner = $relation->getForeignKeyName();
        if (array_any($list->itemForms()[0]->form->fields, fn (Field $field): bool => DeclarationCheck::isNamed($field) && $field->name() === $owner)) {
            $this->check->problems[] = "{$at}: an item writes [{$owner}], which the relation sets. Remove the field.";
        }
        if ($list->order() !== null) {
            $this->check->columns->column("{$at}: orderColumn() [{$list->order()}]", $relation->getRelated(), $list->order(), [ValueKind::Number]);
        }
    }

    /**
     * @param  RelatedColumn<*, mixed>  $column
     * @return BelongsToMany<Model, Model>
     */
    private static function joinTable(RelatedColumn $column): BelongsToMany
    {
        $relation = (new ($column->model()))->{$column->relation()}();
        assert($relation instanceof BelongsToMany);

        return $relation;
    }

    /**
     * A field of a join table's row, which has no policy.
     *
     * @param  Repeater<*>  $list
     */
    private function joinField(string $at, Repeater $list, ItemForm $item, Field $field): void
    {
        $relation = $list->relation === null ? null : self::joinTable($list->relation);
        assert($relation !== null);
        if ($field === $item->form->fields[0]) {
            // It chooses the related record.
            return;
        }
        if ($field->column instanceof RelatedColumn || $field->related !== null || $field instanceof MorphKey || $field instanceof ListField || $field->abilities !== [] || $field->editableAbility !== null) {
            $this->check->problems[] = "{$at} needs a record of its own, and the row of a join table is none.";

            return;
        }
        $at .= " [{$field->name()}]";
        array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}", [...$field->misuses(), ...$field->problems()]));
        if (! $field->isInput()) {
            $row = $relation->newPivot();
            $this->check->columns->column($at, $row, $field->name(), $field->accepts());
            $this->check->columns->nullability($at, $row, $field);
        }
        $this->check->fields->others($at, $item->form->fields, $item->class, $field);
    }

    /**
     * A field of an item that a column keeps.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function itemField(string $at, Resource $resource, ItemForm $item, Field $field): void
    {
        $refused = match (true) {
            $field instanceof Repeater && ! $field->isJson() => 'writes related records, and an item in a column has none.',
            $field->column instanceof RelatedColumn, $field instanceof MorphKey => 'reads a relation, and an item in a column has none.',
            $field->isWriteOnly() || RecordForm::isCurrentPassword($field) => 'is never shown again, so the next save would lose it: keep it on the record.',
            $field->column->isInput => 'is a value that no item keeps.',
            $field instanceof ChoosesRecords && $field->relatedRecords()?->settings->createForm !== null => 'creates its options in a form, which only a field of the form itself opens.',
            default => null,
        };
        $column = $field->column;
        if ($refused !== null || $column instanceof RelatedColumn) {
            $this->check->problems[] = "{$at} {$refused}";

            return;
        }
        if ($column->model() !== $item->class) {
            $this->check->problems[] = "{$at} names a column of {$column->model()}, and the item is of {$item->class}: take it from the closure's argument.";

            return;
        }
        $this->check->fields->held($at, $field, $column);
        array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}", [...$field->misuses(), ...$field->problems()]));
        $this->check->fields->others($at, $item->form->fields, $item->class, $field);
        $this->check->fields->parents($at, $item->form->fields, $field);
        foreach (array_unique(array_filter([...$field->abilities, $field->editableAbility])) as $ability) {
            $this->check->abilities->itemAbility($at, $resource, $ability);
        }
        $this->check->abilities->newTags($at, $field);
        foreach ($field instanceof ChoosesRecords ? array_filter([$field->relatedRecords()]) : [] as $offered) {
            if ($this->check->resourceOf($offered->model) === null) {
                $this->check->problems[] = $this->check->unlisted($at, $offered->model);
            }
            $this->check->fields->offered($at, $resource, $offered);
        }
        if ($field instanceof ListField) {
            $this->items($at, $resource, $field);
        }
        if ($field instanceof RichEditor) {
            $this->editor($at, $resource, $field);
        }
    }

    /**
     * What a rich editor's blocks and mentions need.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function editor(string $at, Resource $resource, RichEditor $editor): void
    {
        if ($editor->mentioned !== null) {
            if ($this->check->resourceOf($editor->mentioned->model) === null) {
                $this->check->problems[] = $this->check->unlisted($at, $editor->mentioned->model);
            }
            $this->check->fields->offered($at, $resource, $editor->mentioned);
        }
        foreach ($editor->contentRules()->blocks as $id => $block) {
            $form = $block::form(new Columns($block));
            $here = "{$at} [{$id}]";
            array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$here}: {$problem}", InputClass::problems($block, $form->fields)));
            if ($form->layouts() !== [] && array_any($form->layouts(), fn (Layout $layout): bool => $layout->actions() !== [] || $layout->shown->abilities !== [])) {
                $this->check->problems[] = "{$here}: a layout of a block's form has actions or an ability, which only the resource's own form has.";
            }
            $this->check->forms->outerFields($here, $form, []);
            foreach ($form->fields as $field) {
                $of = "{$here}: ".DeclarationCheck::kindOf($field)." [{$field->name()}]";
                $isOwn = ! $field->column instanceof RelatedColumn && $field->column->model() === $block && ! $field instanceof ListField && ! $field instanceof HoldsFiles && ! $field->isWriteOnly() && ! $field->column->isInput
                    && ! ($field instanceof ChoosesRecords && $field->relatedRecords() !== null) && ! $field instanceof MorphKey && ! ($field instanceof Select && $field->parentsOfOptions() !== [])
                    && $field->abilities === [] && $field->editableAbility === null && ! ($field instanceof TagsInput && $field->newTagsAbility !== null) && $field->afterStateUpdated === null;
                if (! $isOwn) {
                    $this->check->problems[] = "{$of} asks the server as the user fills it in, and the form of a block has only its own values.";

                    continue;
                }
                array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$of} {$problem}", [...$field->misuses(), ...$field->problems()]));
                $this->check->fields->others($of, $form->fields, $block, $field);
            }
        }
    }
}
