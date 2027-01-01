<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\ClientAction;
use Halogen\Action\Item;
use Halogen\Authorization\AbilityProblems;
use Halogen\DeclarationCheck;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\MisplacedColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Entries\Entry;
use Halogen\Entries\FileEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\TextEntry;
use Halogen\Http\PageResource;
use Halogen\Http\Pages\OfRecord;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Expr;
use Halogen\Schema\Operation;
use Halogen\Table\Computed;
use Halogen\Widgets\RelatedTrend;
use Illuminate\Contracts\Container\BindingResolutionException;
use Illuminate\Database\Eloquent\Model;
use LogicException;
use TypeError;

/**
 * A form and what it places beside its fields.
 *
 * @internal
 */
final readonly class FormProblems
{
    public function __construct(private DeclarationCheck $check) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  bool  $isPage  Whether it's the form of the resource's own pages, which alone run its layouts' actions.
     * @param  bool  $isModal  Whether it's an action's, which the policy's methods decide on without a record.
     * @param  bool  $isItem  Whether it's that of a list's items.
     */
    public function form(string $at, Resource $resource, Form $form, bool $isPage = false, bool $isModal = false, bool $isItem = false): void
    {
        $written = array_merge([], ...array_map(fn (Operation $operation): array => DeclarationCheck::twice(array_map(fn (Field $field): string => $field->name(), array_filter(
            $form->fields,
            fn (Field $field): bool => DeclarationCheck::isNamed($field) && $field->writesOn($operation),
        ))), [Operation::Create, Operation::Edit]));
        foreach (array_unique($written) as $name) {
            $this->check->problems[] = "{$at}: two fields write [{$name}] on one page. Keep one, or hide one there.";
        }
        foreach ($isItem ? [] : array_filter($form->fields, fn (Field $field): bool => $field->isDistinct) as $field) {
            $this->check->problems[] = "{$at}: [{$field->name()}] is `distinct()` among the items of a list, and it's in none.";
        }
        if (! $isPage || $resource->isSimple() || $resource instanceof PageResource) {
            foreach (array_filter($form->fields, fn (Field $field): bool => $field instanceof RelatedRecord) as $field) {
                $this->check->problems[] = "{$at}: a layout edits the related record of [{$field->name()}], which only the form of a resource's own create and edit pages can. Edit it there, or in its own resource.";
            }
        }
        foreach ($resource instanceof PageResource ? $form->fields : [] as $field) {
            if (array_any(OptionSettings::of($field), fn (OptionSettings $settings): bool => $settings->opensModal())) {
                $this->check->problems[] = "{$at}: [{$field->name()}] opens a form or a table of its options, which a page can't. Drop createOptionForm(), editOptionForm() and tableSelect().";
            }
        }
        $isOfRecords = ! $isModal && ! $isItem && ! $resource instanceof PageResource && ($isPage || $resource instanceof ManagedResource);
        $count = $isOfRecords && $resource->hasVersionCheck() ? $resource->resolveVersion()?->name() : null;
        if ($count !== null && array_any($form->fields, fn (Field $field): bool => DeclarationCheck::isNamed($field) && $field->name() === $count && ($field->writesOn(Operation::Create) || $field->writesOn(Operation::Edit)))) {
            $this->check->problems[] = "{$at}: a field writes [{$count}], which counts the saves for the version check. Show it in the infolist or the table instead.";
        }
        if ($form->disabledWhen !== null && ! $isOfRecords) {
            $this->check->problems[] = "{$at}: disabledWhen() reads the record that a resource's own form saves, and this form saves none. Disable its fields.";
        }
        $this->check->colors($at, $form);
        $this->check->drawn($at, [...$form->fields, ...$form->layouts(), ...$form->entries()]);
        $abilities = [];
        foreach ($form->layouts() as $layout) {
            array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$at}: {$problem}", $layout->misuses()));
            foreach (array_diff($layout->shown->abilities, $abilities) as $ability) {
                $isModal
                    ? $this->check->abilities->ability("{$at}: ".class_basename($layout), AbilityProblems::gated($resource), $ability, takesRecord: false)
                    : $this->check->abilities->itemAbility("{$at}: ".class_basename($layout), $resource, $ability);
                $abilities[] = $ability;
            }
        }
        if ($isItem && $form->entries() !== []) {
            $this->check->problems[] = "{$at}: an item of a list shows fields alone. Move its entries out.";
        } else {
            $this->formEntries($at, $resource, $form, $isModal);
        }
        $this->formActions($at, $resource, $form, $isPage);
        if ($form->saveButtons !== [] && ! $isOfRecords) {
            $this->check->problems[] = "{$at}: saveButtons() save a record, which only the form of a resource or of a relation manager does. Remove them.";
        } else {
            $this->saveButtons($at, $resource, $form);
        }
        $cycle = self::cycle(array_filter($form->fields, DeclarationCheck::isNamed(...)));
        if (! $isItem) {
            $this->outerFields($at, $form, []);
        }
        if ($cycle !== []) {
            $this->check->problems[] = "{$at}: the conditions that hide or disable [".implode('] and [', $cycle).'] read these fields themselves, so the form never settles which of them it submits. Remove one of the conditions.';
        }
    }

    /**
     * The entries among a form's fields, which show the record's own columns.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function formEntries(string $at, Resource $resource, Form $form, bool $isModal): void
    {
        $shown = array_merge(array_map(fn (Entry $entry): Shown => $entry->shown, $form->entries()), array_map(fn (Layout $layout): Shown => $layout->shown, $form->layouts()));
        if (array_any($shown, fn (Shown $one): bool => $one->conditions !== [] || $one->lazy !== null)) {
            $this->check->problems[] = "{$at} has visibleUsing() or lazy(), which read the record of an infolist. A form takes visibleWhen().";
        }
        foreach ($form->entries() as $entry) {
            $name = class_basename($entry)." [{$entry->name()}]";
            $isPrivate = ($entry instanceof FileEntry || $entry instanceof ImageEntry || $entry instanceof TextEntry) && $entry->storage()?->isPublic() === false;
            if ($isPrivate && $resource instanceof PageResource) {
                $this->check->problems[] = "{$at}: {$name} shows files of a private disk, whose links go to those who may view the record that holds them. A page has none.";
            }
            if ($resource instanceof PageResource) {
                if ($entry->suffixAction !== null || ! $entry->column instanceof Computed && ! ($entry->column instanceof ModelColumn && $entry->column->isOfAction())) {
                    $this->check->problems[] = "{$at}: {$name} shows what the page's data doesn't hold. Take its column from the closure's argument, or compute it.";
                }
            } elseif ($isModal) {
                $this->check->problems[] = "{$at}: {$name} shows the record among an action's fields: move it to the modal's content().";
            } elseif ($entry->suffixAction !== null || $entry->column instanceof RelatedColumn || $entry->column instanceof Relation || $entry->column instanceof Aggregate || $entry->column instanceof RelatedTrend) {
                $this->check->problems[] = "{$at}: {$name} shows a relation, an aggregate or an action, which an infolist's entry alone does.";
            } else {
                $this->check->entries->entry("{$at}: ".class_basename($entry), $resource, $entry, isModal: false);
            }
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function formActions(string $at, Resource $resource, Form $form, bool $isPage): void
    {
        $items = array_merge([], ...array_map(fn (Field|Layout $part): array => $part->actions(), [...$form->fields, ...$form->layouts()]));
        // The browser alone runs a client action, which the modal of a simple resource's list shows too.
        if ($isPage && $resource->isSimple() && ! $resource instanceof PageResource) {
            $items = array_values(array_filter($items, fn (Item|string $item): bool => ! $item instanceof ClientAction));
            $isPage = false;
        }
        if ($items === []) {
            return;
        }
        if ($resource instanceof PageResource && $resource->page instanceof OfRecord) {
            $this->check->problems[] = "{$at}: a record's page runs no action of its form. Place it on the resource's form, or in the header of its edit page.";

            return;
        }
        if (! $isPage) {
            $this->check->problems[] = "{$at}: only the form of a resource's create and edit pages, and that of a FormPage, runs actions on what it holds. Remove them.";

            return;
        }
        try {
            $actions = $this->check->boundActions->inLayout($resource, $items)->all();
        } catch (LogicException|TypeError|BindingResolutionException $error) {
            $this->check->problems[] = "{$at}: ".MisplacedColumn::reason($error, $resource);

            return;
        }
        $names = array_map(fn (BoundAction $action): string => $action->name, $actions);
        foreach ($actions as $action) {
            $this->check->actions->action($resource, "{$at}: [{$action->name}]", $action, $action->kind === ActionKind::Form);
        }
        foreach (array_unique(array_diff_key($names, array_unique($names))) as $name) {
            $this->check->problems[] = "{$at}: two actions are [{$name}]. Give one a name() of its own.";
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function saveButtons(string $at, Resource $resource, Form $form): void
    {
        foreach (DeclarationCheck::twice(array_map(fn (SaveButton $button): string => $button->name, $form->saveButtons)) as $name) {
            $this->check->problems[] = "{$at}: two save buttons are [{$name}]. Give each a name of its own.";
        }
        foreach ($form->saveButtons as $button) {
            $of = "{$at}: the save button [{$button->name}]";
            if (trim($button->name) === '' || $button->names() === []) {
                $this->check->problems[] = trim($button->name) === ''
                    ? "{$at}: a save button has no name."
                    : "{$of} sets nothing, as the form's own save does. Give it a field with set().";
            }
            foreach ($button->names() as $name) {
                $fields = array_filter($form->fields, fn (Field $field): bool => DeclarationCheck::isNamed($field) && $field->name() === $name);
                $written = array_filter($fields, fn (Field $field): bool => $field->isWritable());
                if ($written === []) {
                    $this->check->problems[] = $fields === []
                        ? "{$of} sets [{$name}], which the form has no field for. Add one: Hidden::make() shows nothing."
                        : "{$of} sets [{$name}], which no page of the form writes.";
                } elseif (array_any($fields, fn (Field $field): bool => $field->isWriteOnly() || $field->isTranslatable() || $field instanceof ListField || $field instanceof FileUpload)) {
                    $this->check->problems[] = "{$of} sets [{$name}]. It sets no password, file, list of items or translatable field.";
                }
            }
            foreach ($button->shown->abilities as $ability) {
                $this->check->abilities->itemAbility($of, $resource, $ability);
            }
        }
    }

    /**
     * The fields of the forms around that a form of items reads.
     *
     * @param  list<array{Form, string}>  $around  Each form around this one from the outermost, with its field that holds the items.
     */
    public function outerFields(string $at, Form $form, array $around): void
    {
        foreach (array_filter($form->fields, DeclarationCheck::isNamed(...)) as $field) {
            $base = $field->base();
            $conditions = array_filter([$base->visibleWhen, $base->hiddenWhen, $base->disabledWhen, $base->requiredWhen], fn (mixed $condition): bool => $condition instanceof Expr);
            $currency = $field instanceof TextInput ? $field->currencyField() : null;
            if ($currency !== null && ! str_starts_with($currency, FieldValue::OUTER) && ! array_any($form->fields, fn (Field $other): bool => DeclarationCheck::isNamed($other) && $other->name() === $currency)) {
                $this->check->problems[] = "{$at}: ".DeclarationCheck::kindOf($field)." [{$field->name()}] takes the currency of its amount from [{$currency}], which no field of the form writes. Add one of that column, or read one of the form around an item with outerField().";
            }
            $names = array_merge($field instanceof Select ? $field->parentsOfOptions() : [], $currency === null ? [] : [$currency], ...array_map(Condition::fields(...), array_values($conditions)));
            foreach (array_unique($names) as $name) {
                $outer = (string) preg_replace('~^(\.\./)+~', '', $name);
                $forms = intdiv(strlen($name) - strlen($outer), strlen(FieldValue::OUTER));
                [$read, $list] = $around[count($around) - $forms] ?? [null, ''];
                $problem = match (true) {
                    $forms === 0 => null,
                    $read === null => 'no form is that far around it',
                    $list === $outer => 'that field holds the item itself',
                    ! array_any($read->fields, fn (Field $field): bool => DeclarationCheck::isNamed($field) && $field->name() === $outer) => 'the form around it has no such field',
                    default => null,
                };
                if ($problem !== null) {
                    $this->check->problems[] = "{$at}: ".DeclarationCheck::kindOf($field)." [{$field->name()}] reads [{$name}] with outerField(), and {$problem}".'. Take a field of the form that holds the item\'s list, and add outer() for each form further out.';
                }
            }
        }
        foreach ($form->fields as $field) {
            foreach ($field instanceof ListField ? $field->itemForms() : [] as $item) {
                $this->outerFields($at.' '.DeclarationCheck::kindOf($field)." [{$field->name()}]".($item->block === null ? '' : " [{$item->block}]"), $item->form, [...$around, [$form, $field->name()]]);
            }
        }
    }

    /**
     * Fields whose conditions read one another in a circle, or none. A layout's conditions are its fields' too.
     *
     * @param  array<Field>  $fields
     * @return list<string>
     */
    private static function cycle(array $fields): array
    {
        $reads = [];
        foreach ($fields as $field) {
            $base = $field->base();
            $conditions = array_filter([$base->visibleWhen, $base->hiddenWhen, $base->disabledWhen], fn (mixed $condition): bool => $condition instanceof Expr);
            $reads[$field->name()] = array_merge($reads[$field->name()] ?? [], ...array_map(Condition::fields(...), array_values($conditions)));
        }
        // Those that read none of the rest, or that none of the rest reads, are in no circle.
        do {
            $before = count($reads);
            $read = array_merge([], ...array_values($reads));
            $reads = array_filter($reads, fn (array $names, int|string $name): bool => array_intersect_key(array_flip($names), $reads) !== [] && in_array((string) $name, $read, true), ARRAY_FILTER_USE_BOTH);
        } while (count($reads) < $before);

        return array_map(strval(...), array_keys($reads));
    }

    /** @param \Halogen\Resource<Model> $related */
    public function createForm(string $at, Resource $related, OfferedRecords $offered): void
    {
        $form = $offered->createForm();
        if ($form === null) {
            $this->check->problems[] = "{$at} returns no Form.";

            return;
        }
        $this->form($at, $related, $form);
        $own = [];
        foreach ($related->resolveForm()->fields as $field) {
            $own[$field->name()] = $field;
        }
        $names = array_map(fn (Field $field): string => $field->name(), array_filter($form->fields, DeclarationCheck::isNamed(...)));
        $unknown = array_diff($names, array_keys($own));
        $missing = array_diff(array_keys(array_filter($own, fn (Field $field): bool => $field->requiresOn(Operation::Create) && $field->writesOn(Operation::Create) && ! $field->hasDefaultUsing() && $field->defaults() === [])), $names);
        if ($unknown !== []) {
            $this->check->problems[] = "{$at} has [".implode('], [', $unknown).'], which '.$related::class."'s own form lacks.";
        }
        if ($missing !== []) {
            $this->check->problems[] = "{$at} leaves out [".implode('], [', $missing).'], which '.$related::class.' requires.';
        }
        foreach ($form->fields as $field) {
            $this->check->fields->item($related, "{$at}: ".class_basename($field), $field);
        }
    }
}
