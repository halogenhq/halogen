<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\Action;
use Halogen\Action\FormAction;
use Halogen\Action\Item;
use Halogen\Entries\Entry;
use Halogen\Schema\Absent;
use Halogen\Schema\Component;
use Halogen\Schema\EntryAction;
use Halogen\Schema\FormAction as Schema;
use Halogen\Schema\Operation;
use Halogen\Schema\SectionAction;
use Halogen\Schema\SectionHeaderAction;

/**
 * What the user sees of a form.
 *
 * @internal
 */
readonly class ShownForm
{
    /** @var array<string, Field> */
    private array $fields;

    /**
     * @param  list<Field>  $fields
     * @param  Closure(string): bool  $allows  Whether the policy's method lets the user see what asks for it.
     * @param  (Closure(list<Item|class-string<FormAction<*, *>>>): list<Schema|SectionAction>)|null  $actions  How the wire describes a layout's actions, in a form that runs them.
     * @param  bool  $isLocked  Whether nobody may save the form.
     * @param  string|null  $lockReason  Why, which the form shows above the fields.
     */
    public function __construct(array $fields, private Closure $allows, private ?Closure $actions = null, public bool $isLocked = false, public ?string $lockReason = null)
    {
        if ($isLocked) {
            array_map(fn (Field $field): Field => $field->lock(), $fields);
        }
        $this->fields = array_combine(array_map(self::key(...), $fields), $fields);
    }

    /** The field with what the policy leaves the user, or null for one that they don't see. */
    public function field(Field $field): ?Field
    {
        return $this->fields[self::key($field)] ?? null;
    }

    /** Two fields may write one column, each on pages of its own. */
    private static function key(Field $field): string
    {
        return implode(' ', [$field->name(), ...array_map(fn (Operation $operation): string => $operation->value, array_filter(Operation::cases(), $field->showsOn(...)))]);
    }

    /** @return list<Field> */
    public function fields(): array
    {
        return array_values($this->fields);
    }

    public function shows(Shown $shown): bool
    {
        return array_all($shown->abilities, $this->allows);
    }

    /**
     * @param  list<Item|class-string<FormAction<*, *>>>  $actions
     * @return list<Schema|SectionAction>|Absent
     */
    public function actions(array $actions): array|Absent
    {
        return $this->actions === null || $actions === [] ? Absent::Property : ($this->actions)($actions);
    }

    /**
     * Those of a place that saves nothing.
     *
     * @param  list<Item|class-string<FormAction<*, *>>>  $actions
     * @return list<Schema>|Absent
     */
    public function formActions(array $actions): array|Absent
    {
        $drawn = $this->actions($actions);

        return $drawn instanceof Absent ? $drawn : array_values(array_filter($drawn, fn (Schema|SectionAction $action): bool => $action instanceof Schema));
    }

    /**
     * Those of a section's header.
     *
     * @param  list<Item|class-string<FormAction<*, *>|Action<*, *>>>  $actions
     * @return list<SectionHeaderAction>|Absent
     */
    public function headerActions(array $actions): array|Absent
    {
        return $this->formActions(array_values(array_filter($actions, fn (Item|string $action): bool => $action instanceof Item || is_a($action, FormAction::class, true))));
    }

    /** The action beside an entry's value, which an infolist alone shows. */
    public function suffix(Entry $entry): EntryAction|Absent
    {
        return Absent::Property;
    }

    /** What a repeated entry shows of each of its items, whose own conditions read the item. */
    public function ofItems(): self
    {
        return new self([], $this->allows);
    }

    /**
     * @param  list<Field|FormComponent>  $components
     * @return list<Component>
     */
    public function draw(array $components): array
    {
        return array_merge([], ...array_map(fn (Field|FormComponent $component): array => match (true) {
            $component instanceof Field => $this->drawn($this->field($component)),
            default => array_filter([$component->toSchema($this)]),
        }, $components));
    }

    /** @return list<Component> The field, or those of the related record that a layout edits. */
    private function drawn(?Field $field): array
    {
        return match (true) {
            $field === null => [],
            $field instanceof RelatedRecord => $field->draw(),
            default => [$field->withActions($this)->toSchema()],
        };
    }
}
