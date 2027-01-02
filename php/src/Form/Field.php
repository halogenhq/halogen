<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\FormAction;
use Halogen\Action\Input;
use Halogen\Action\Item;
use Halogen\Action\SaveSectionAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\I18n\Words;
use Halogen\RelatedValues\RelatedValue;
use Halogen\Schema\Absent;
use Halogen\Schema\Color;
use Halogen\Schema\Component;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Derive;
use Halogen\Schema\DeriveFrom;
use Halogen\Schema\DeriveTemplate;
use Halogen\Schema\Expr;
use Halogen\Schema\FieldBase;
use Halogen\Schema\FieldSlot;
use Halogen\Schema\FormAction as Schema;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;
use Halogen\Schema\SelectOption;
use Halogen\Support\RecordKey;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

use function Illuminate\Support\enum_value;

abstract class Field
{
    use HasRules, HasState, TakesPlace;

    /** @var list<string> What the policy must let a user do before they see the field. */
    public private(set) array $abilities = [];

    /** @var list<string> What the layouts around it ask for. */
    private array $layoutAbilities = [];

    /** @var list<string> */
    private array $layoutEditableAbilities = [];

    public private(set) ?string $editableAbility = null;

    /**
     * What keeps the field's value where the record has no column of it.
     *
     * @internal
     *
     * @var RelatedValue<Model, mixed>|null
     */
    public protected(set) ?RelatedValue $related = null;

    public private(set) bool $isRequired = false;

    /** @var list<Operation> */
    private array $requiredOn = [];

    /** @var list<Operation> */
    private array $disabledOn = [];

    /** @var list<Operation> */
    private array $hiddenOn = [];

    /** @var list<Operation> */
    private array $visibleOn = [];

    private bool $isDisabled = false;

    private bool $isReadOnly = false;

    /** @internal */
    public private(set) bool $isLocked = false;

    private bool $isDehydratedWhenHidden = false;

    private ?Expr $visibleWhen = null;

    private ?Expr $hiddenWhen = null;

    private ?Expr $requiredWhen = null;

    private ?Expr $disabledWhen = null;

    private ?string $label = null;

    private bool $hasHiddenLabel = false;

    private ?string $placeholder = null;

    private string|Markdown|null $helperText = null;

    private string|Markdown|null $hint = null;

    private Icon|CustomIcon|null $hintIcon = null;

    private ?string $hintIconTooltip = null;

    private Color|CustomColor|null $hintColor = null;

    /** @var list<Slot> */
    private array $afterLabel = [];

    /** @var list<Slot> */
    private array $belowContent = [];

    private bool $hasInlineLabel = false;

    private bool $hasRequiredMark = true;

    private ?bool $isLivelyValidated = null;

    private bool $hasAutofocus = false;

    private ?DeriveFrom $deriveFrom = null;

    private mixed $default = null;

    /** @var (Closure(): mixed)|null */
    private ?Closure $defaultUsing = null;

    private static bool $withholdsDefaults = false;

    /** What the create page's URL starts the field with. */
    private mixed $started = null;

    /** @var list<Item|class-string<FormAction<*, *>>> */
    private array $hintActions = [];

    /** @var list<Item|class-string<FormAction<*, *>>> */
    protected array $prefixActions = [];

    /** @var list<Item|class-string<FormAction<*, *>>> */
    protected array $suffixActions = [];

    /** @var array{hint?: list<Schema>|Absent, prefix?: list<Schema>|Absent, suffix?: list<Schema>|Absent} Those that the user sees. */
    private array $drawnActions = [];

    /** @param Column<Model|Input, mixed>|RelatedColumn<*, mixed> $column */
    final protected function __construct(public readonly Column|RelatedColumn $column) {}

    /** @return list<ValueKind> */
    abstract public function accepts(): array;

    /** @internal */
    abstract public function toSchema(): Component;

    /** @internal What an import reads the field's cells by, worked out once for all of its rows. */
    final public function importedAs(): Component
    {
        return once(fn (): Component => self::withholdingDefaults($this->toSchema(...)));
    }

    /**
     * @internal
     *
     * @return list<string|Closure>
     */
    abstract public function validationRules(): array;

    /**
     * The rules of a choice, whose options may depend on the form's values.
     *
     * @internal
     *
     * @return list<Closure>
     */
    public function choiceRules(SubmittedForm $form): array
    {
        return [];
    }

    /** @internal Whether the server finds the options on each request. */
    public function findsOptions(): bool
    {
        return false;
    }

    /**
     * @internal
     *
     * @param  list<string>  $parents
     * @return list<SelectOption>
     */
    public function find(string $search, array $parents): array
    {
        return [];
    }

    /**
     * @internal
     *
     * @return list<string>
     */
    public function parentsOfOptions(): array
    {
        return [];
    }

    /**
     * The fields whose values decide what this one takes. A write that changes one of them checks this one too.
     *
     * @internal
     *
     * @return list<string>
     */
    public function dependsOn(): array
    {
        return [];
    }

    /** Replaces the label that the column's name gives. */
    public function label(string $label): static
    {
        $this->label = $label;

        return $this;
    }

    public function hiddenLabel(): static
    {
        $this->hasHiddenLabel = true;

        return $this;
    }

    /** Puts the label beside the input rather than above it. */
    public function inlineLabel(): static
    {
        $this->hasInlineLabel = true;

        return $this;
    }

    /** Adds a note after the label, such as who sees the value. */
    public function afterLabel(Slot $slot): static
    {
        $this->afterLabel[] = $slot;

        return $this;
    }

    /** Adds a note under the input, or the count of its characters. */
    public function belowContent(Slot $slot): static
    {
        $this->belowContent[] = $slot;

        return $this;
    }

    public function placeholder(string $placeholder): static
    {
        $this->placeholder = $placeholder;

        return $this;
    }

    public function helperText(string|Markdown $text): static
    {
        $this->helperText = $text;

        return $this;
    }

    public function hint(string|Markdown $hint): static
    {
        $this->hint = $hint;

        return $this;
    }

    public function hintIcon(Icon|CustomIcon $icon): static
    {
        $this->hintIcon = $icon;

        return $this;
    }

    /** Turns the hint's icon into a button that shows this text. */
    public function hintIconTooltip(string $tooltip): static
    {
        $this->hintIconTooltip = $tooltip;

        return $this;
    }

    /** The color of the hint and of its icon. */
    public function hintColor(Color|CustomColor $color): static
    {
        $this->hintColor = $color;

        return $this;
    }

    /**
     * Adds an action beside the hint, such as one that shortens the value.
     *
     * @param  Item|class-string<FormAction<*, *>>  $action
     */
    public function hintAction(Item|string $action): static
    {
        $this->hintActions[] = $action;

        return $this;
    }

    public function autofocus(): static
    {
        $this->hasAutofocus = true;

        return $this;
    }

    public function required(): static
    {
        $this->isRequired = true;

        return $this;
    }

    public function requiredOn(Operation ...$operations): static
    {
        $this->requiredOn = self::add($this->requiredOn, $operations);

        return $this;
    }

    /** It takes the place of an earlier one, and of what `requiredIf()` and the like added. */
    public function requiredWhen(Expr $condition): static
    {
        $this->requiredWhen = $condition;

        return $this;
    }

    /** Leaves out the mark beside a required field's label. */
    public function withoutRequiredMark(): static
    {
        $this->hasRequiredMark = false;

        return $this;
    }

    /** Checks the value on the server once the user leaves the field, rather than when they save. */
    public function liveValidation(): static
    {
        $this->isLivelyValidated = true;

        return $this;
    }

    public function withoutLiveValidation(): static
    {
        $this->isLivelyValidated = false;

        return $this;
    }

    /** Shows the field without letting the user change it. A write never takes it, whatever the request carries. */
    public function disabled(): static
    {
        $this->isDisabled = true;

        return $this;
    }

    public function disabledOn(Operation ...$operations): static
    {
        $this->disabledOn = self::add($this->disabledOn, $operations);

        return $this;
    }

    public function disabledWhen(Expr $condition): static
    {
        $this->disabledWhen = $condition;

        return $this;
    }

    /** Shows the value as text that the user may select. As with a disabled field, a write never takes it. */
    public function readOnly(): static
    {
        $this->isReadOnly = true;

        return $this;
    }

    /**
     * Read-only for a user whom the policy refuses the change. The label still marks what the column needs.
     *
     * @internal
     */
    public function lock(): static
    {
        $this->isLocked = true;

        return $this;
    }

    /**
     * The field as an import writes it, which sets what the page only shows. The policy's refusal stays.
     *
     * @internal
     */
    public function open(): static
    {
        [$this->isDisabled, $this->isReadOnly, $this->disabledOn] = [false, false, []];

        return $this;
    }

    public function hiddenOn(Operation ...$operations): static
    {
        $this->hiddenOn = self::add($this->hiddenOn, $operations);

        return $this;
    }

    /** Shows the field on these pages alone. */
    public function visibleOn(Operation ...$operations): static
    {
        $this->visibleOn = self::add($this->visibleOn, $operations);

        return $this;
    }

    public function hiddenWhen(Expr $condition): static
    {
        $this->hiddenWhen = $condition;

        return $this;
    }

    public function visibleWhen(Expr $condition): static
    {
        $this->visibleWhen = $condition;

        return $this;
    }

    /** Submits, validates and writes the value while a condition hides the field. */
    public function dehydratedWhenHidden(): static
    {
        $this->isDehydratedWhenHidden = true;

        return $this;
    }

    public function visibleFor(string $ability): static
    {
        $this->abilities[] = $ability;

        return $this;
    }

    /** Lets only the users whom the policy's ability allows change the field. The others see it disabled. */
    public function editableFor(string $ability): static
    {
        $this->editableAbility = $ability;

        return $this;
    }

    /**
     * Follows another field's value until the user edits this one.
     *
     * @param  Column<Model|Input, mixed>  $column
     */
    public function deriveFrom(Column $column, Derive $using): static
    {
        $this->deriveFrom = new DeriveFrom($column->name(), $using);

        return $this;
    }

    /**
     * Fills in a template from other fields, as `deriveFromTemplate('{} {}', $user->first_name, $user->last_name)` does.
     *
     * @param  Column<Model|Input, mixed>  $first
     * @param  Column<Model|Input, mixed>  ...$others
     */
    public function deriveFromTemplate(string $template, Column $first, Column ...$others): static
    {
        $this->deriveFrom = new DeriveFrom($first->name(), new DeriveTemplate(Template::fill($template, array_values([$first, ...$others]))));

        return $this;
    }

    /**
     * Works out what the create page starts with on each request, as from its user. `null` starts with nothing.
     *
     * @param  Closure(): mixed  $default
     */
    public function defaultUsing(Closure $default): static
    {
        $this->defaultUsing = $default;

        return $this;
    }

    /**
     * @internal
     *
     * @return list<Item|class-string<FormAction<*, *>>>
     */
    public function actions(): array
    {
        return [...$this->hintActions, ...$this->prefixActions, ...$this->suffixActions];
    }

    /**
     * The field with its actions as the form draws them.
     *
     * @internal
     */
    public function withActions(ShownForm $form): static
    {
        if ($this->actions() === []) {
            return $this;
        }
        $field = clone $this;
        $field->drawnActions = [
            'hint' => $form->formActions($this->hintActions),
            'prefix' => $form->formActions($this->prefixActions),
            'suffix' => $form->formActions($this->suffixActions),
        ];

        return $field;
    }

    /** The column that the field writes. */
    public function name(): string
    {
        return $this->column->name();
    }

    /** @internal */
    public function resolvedLabel(): string
    {
        return $this->label ?? Words::column($this->column instanceof RelatedColumn ? $this->column->relation() : $this->column->name());
    }

    /** @internal Whether a closure gives its default, which may differ for each user. */
    public function hasDefaultUsing(): bool
    {
        return $this->defaultUsing !== null;
    }

    /**
     * What a create without the field's value writes.
     *
     * @internal
     *
     * @return array<string, mixed>
     */
    public function defaults(): array
    {
        if ($this->started !== null) {
            return [$this->name() => $this->started];
        }
        $default = match (true) {
            $this->defaultUsing === null => $this->default,
            self::$withholdsDefaults => null,
            default => ($this->defaultUsing)(),
        };

        return $default === null ? [] : [$this->name() => $this->toDefault($default)];
    }

    /**
     * The field as the create page's URL starts it, or as it is where the URL holds no value of its kind.
     *
     * @internal
     */
    public function startingWith(mixed $asked): static
    {
        $texts = is_array($asked) && array_is_list($asked) ? $asked : [$asked];
        // Text that isn't UTF-8 has no place in the page's JSON.
        if (! array_all($texts, fn (mixed $text): bool => is_string($text) && mb_check_encoding($text, 'UTF-8'))) {
            return $this;
        }
        /** @var list<string> $texts */
        $value = $this->takesTexts() ? $texts : (is_string($asked) ? $this->read($asked) : null);
        if ($value === null) {
            return $this;
        }
        $field = clone $this;
        $field->started = $value;

        return $field;
    }

    /**
     * What a value that the user leaves blank writes.
     *
     * @internal
     */
    public function blank(): mixed
    {
        return null;
    }

    /**
     * Whether the value is the one that a page shows a field without a value with.
     *
     * @internal
     */
    public function isEmptyOnPage(mixed $value): bool
    {
        return blank($value) || $value === $this->blank();
    }

    /**
     * Whether a page leaves the field's value out, as a password's.
     *
     * @internal
     */
    public function isWriteOnly(): bool
    {
        return false;
    }

    /**
     * What the value is, for a program that fills in the field, where its type doesn't say.
     *
     * @internal
     */
    public function valueDescription(): ?string
    {
        return null;
    }

    /**
     * The record's value as the form's conditions read it.
     *
     * @internal
     */
    public function hydrate(mixed $value, Model $record): mixed
    {
        return $value;
    }

    /**
     * A hydrated value as JSON writes it.
     *
     * @internal
     */
    public function encode(mixed $value): mixed
    {
        return $value;
    }

    /**
     * The browser's value as the rules and the conditions read it.
     *
     * @internal
     */
    public function clean(mixed $value): mixed
    {
        return $value;
    }

    /**
     * A value as a rule compares it with another's.
     *
     * @internal
     */
    public function comparable(mixed $value): mixed
    {
        return $value;
    }

    /**
     * The browser's value as the model takes it.
     *
     * @internal
     */
    public function dehydrate(mixed $value): mixed
    {
        return $value;
    }

    /**
     * @internal
     *
     * @return list<string> Those that the policy must all allow before a user sees the field.
     */
    public function abilitiesToSee(): array
    {
        return [...$this->abilities, ...$this->layoutAbilities];
    }

    /**
     * @internal
     *
     * @return list<string> Those that the policy must all allow before a user who sees the field changes it.
     */
    public function abilitiesToEdit(): array
    {
        return array_values(array_filter([$this->editableAbility, ...$this->layoutEditableAbilities]));
    }

    /**
     * Shows the field only where the layout around it shows. While the layout is hidden, the field submits nothing.
     *
     * @internal
     */
    public function hideWithin(Shown $outer): void
    {
        [$this->layoutAbilities, $this->layoutEditableAbilities] = [$outer->abilities, $outer->editableAbilities];
        $this->hiddenOn(...$outer->hiddenOn);
        if ($outer->visibleWhen !== null) {
            $this->visibleWhen = $this->visibleWhen?->and($outer->visibleWhen) ?? $outer->visibleWhen;
        }
        if ($outer->hiddenWhen !== null) {
            $this->hiddenWhen = $this->hiddenWhen?->or($outer->hiddenWhen) ?? $outer->hiddenWhen;
        }
        if ($outer->disabledWhen !== null) {
            $this->disabledWhen = $this->disabledWhen?->or($outer->disabledWhen) ?? $outer->disabledWhen;
        }
    }

    /** @internal Whether some users or some records don't show the field. */
    public function isConditional(): bool
    {
        return $this->abilitiesToSee() !== [] || $this->visibleWhen !== null || $this->hiddenWhen !== null;
    }

    /** @internal */
    public function writesOn(Operation $operation): bool
    {
        return ! $this->isLocked && $this->takesOn($operation);
    }

    /** @internal Whether the create page or the edit page writes it. */
    public function isWritable(): bool
    {
        return $this->writesOn(Operation::Create) || $this->writesOn(Operation::Edit);
    }

    /** @internal Whether the page shows what a hook sets in the field, which a save of a read-only one leaves out. */
    public function isSetOn(Operation $operation): bool
    {
        return ! $this->isLocked && $this->isEnabledOn($operation);
    }

    private function takesOn(Operation $operation): bool
    {
        return ! $this->isReadOnly && $this->isEnabledOn($operation);
    }

    private function isEnabledOn(Operation $operation): bool
    {
        return ! $this->isDisabled && $this->showsOn($operation) && ! in_array($operation, $this->disabledOn, true);
    }

    /** @internal */
    public function showsOn(Operation $operation): bool
    {
        return ! in_array($operation, $this->hiddenOperations(), true);
    }

    /** @internal */
    public function requiresOn(Operation $operation): bool
    {
        return $this->isRequired || in_array($operation, $this->requiredOn, true);
    }

    /**
     * Whether a user can leave the column without a value.
     *
     * @internal
     */
    public function mayWriteNull(): bool
    {
        return ($this->blank() === null || $this->isWriteOnly()) && $this->mayStayBlank();
    }

    /**
     * Whether a write may give the column an empty text, which the rules of a lookup skip.
     *
     * @internal
     */
    public function mayWriteEmptyText(): bool
    {
        return $this->blank() === '' && $this->mutates === [] && ! $this->isWriteOnly() && $this->mayStayBlank();
    }

    private function mayStayBlank(): bool
    {
        // A blank password on an edit keeps the record's.
        $operations = $this->isInput() || $this->related !== null ? [] : ($this->isWriteOnly() ? [Operation::Create] : [Operation::Create, Operation::Edit]);

        return ! $this->hasDefault() && $this->requiredWhen === null
            && array_any($operations, fn (Operation $operation): bool => $this->writesOn($operation) && ! $this->requiresOn($operation));
    }

    /**
     * Whether a modal may give the action no value of the field.
     *
     * @internal
     */
    public function mayBeMissing(): bool
    {
        $isAsked = $this->requiresOn(Operation::Create) || $this->hasDefaultUsing() || $this->defaults() !== [] || $this->blank() !== null;

        return ! $isAsked || ! $this->writesOn(Operation::Create) || $this->abilitiesToSee() !== [] || $this->abilitiesToEdit() !== []
            || $this->visibleWhen !== null || $this->hiddenWhen !== null || $this->disabledWhen !== null;
    }

    /**
     * What the field's own setters ask for that they can't have, for the boot check.
     *
     * @internal
     *
     * @return list<string>
     */
    public function misuses(): array
    {
        return array_keys(array_filter([
            'counts its characters after its label: do it under the input, with `belowContent()`.' => array_any($this->afterLabel, fn (Slot $slot): bool => $slot->countsCharacters()),
            'waits to send its state, and has no `afterStateUpdated()` that reads it.' => $this->live !== null && $this->afterStateUpdated === null,
            'saves a section: move SaveSectionAction to a section\'s footer.' => array_any($this->actions(), fn (Item|string $action): bool => $action instanceof SaveSectionAction),
        ]));
    }

    /**
     * What the field asks for that its column can't give, for the boot check.
     *
     * @internal
     *
     * @return list<string>
     */
    public function problems(): array
    {
        return [];
    }

    /** Whether the column can't hold that nothing is chosen, so that the form asks for a choice. */
    protected function needsChoice(): bool
    {
        return false;
    }

    /**
     * Describes forms without what `defaultUsing()` works out from the user.
     *
     * @internal
     *
     * @template TResult
     *
     * @param  Closure(): TResult  $run
     * @return TResult
     */
    public static function withholdingDefaults(Closure $run): mixed
    {
        $before = self::$withholdsDefaults;
        self::$withholdsDefaults = true;
        try {
            return $run();
        } finally {
            self::$withholdsDefaults = $before;
        }
    }

    /** @internal */
    public function base(): FieldBase
    {
        $default = $this->defaults();
        $isWithheld = self::$withholdsDefaults && $this->defaultUsing !== null;
        $isChosen = $default === [] && ! $isWithheld && $this->requiredWhen === null && $this->needsChoice();
        $requiredOn = array_values(array_filter([Operation::Create, Operation::Edit], fn (Operation $operation): bool => $this->requiresOn($operation) || $isChosen && $this->takesOn($operation)));
        $isRequired = count($requiredOn) === 2;
        $hiddenOn = $this->hiddenOperations();
        $flag = fn (bool $isSet): bool|Absent => $isSet ? true : Absent::Property;

        return new FieldBase(
            label: $this->resolvedLabel(),
            name: $this->name(),
            required: $isRequired,
            afterLabel: self::slots($this->afterLabel),
            autofocus: $flag($this->hasAutofocus),
            belowContent: self::slots($this->belowContent),
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
            default: match (true) {
                $isWithheld => '[defaultUsing]',
                $default === [] => Absent::Property,
                default => $this->encode($default[$this->name()]),
            },
            dehydratedWhenHidden: $flag($this->isDehydratedWhenHidden),
            deriveFrom: $this->deriveFrom ?? Absent::Property,
            disabled: $flag($this->isDisabled),
            disabledOn: $this->disabledOn === [] || $this->isDisabled ? Absent::Property : $this->disabledOn,
            disabledWhen: $this->disabledWhen ?? Absent::Property,
            helperText: is_string($this->helperText) ? $this->helperText : Absent::Property,
            helperTextHtml: $this->helperText instanceof Markdown ? $this->helperText->toHtml() : Absent::Property,
            hiddenLabel: $flag($this->hasHiddenLabel),
            hiddenOn: $hiddenOn === [] ? Absent::Property : $hiddenOn,
            hiddenWhen: $this->hiddenWhen ?? Absent::Property,
            hint: is_string($this->hint) ? $this->hint : Absent::Property,
            hintActions: $this->drawnActions['hint'] ?? Absent::Property,
            hintHtml: $this->hint instanceof Markdown ? $this->hint->toHtml() : Absent::Property,
            hintColor: $this->hintColor ?? Absent::Property,
            hintIcon: $this->hintIcon ?? Absent::Property,
            hintIconTooltip: $this->hintIconTooltip ?? Absent::Property,
            inlineLabel: $flag($this->hasInlineLabel),
            live: $this->liveField(),
            liveValidation: ($this->isLivelyValidated ?? FormDefaults::current()->isLivelyValidated) ?: Absent::Property,
            placeholder: $this->placeholder ?? Absent::Property,
            prefixActions: $this->drawnActions['prefix'] ?? Absent::Property,
            readOnly: $flag($this->isReadOnly || $this->isLocked),
            suffixActions: $this->drawnActions['suffix'] ?? Absent::Property,
            translatable: $flag($this->isTranslatable()),
            requiredLocales: $this->neededLocales() ?: Absent::Property,
            requiredOn: $isRequired || $requiredOn === [] ? Absent::Property : $requiredOn,
            requiredWhen: $this->requiredWhen ?? Absent::Property,
            visibleTo: $flag($this->abilities !== []),
            visibleWhen: $this->visibleWhen ?? Absent::Property,
            withoutRequiredMark: $flag(! $this->hasRequiredMark),
        );
    }

    /**
     * The name that a rule's message calls the field.
     *
     * @internal
     */
    public function attribute(): string
    {
        if ($this->validationAttribute !== null) {
            return $this->validationAttribute;
        }
        $label = $this->resolvedLabel();

        // `ID` stays as it is.
        return Str::isMatch('/^.\p{Lu}/u', $label) ? $label : Str::lcfirst($label);
    }

    /** @internal The field of one language, as a change of that language alone shows. */
    public function inOneLanguage(): static
    {
        return $this;
    }

    /** @internal Whether it keeps a value for each language that the panel's records are written in. */
    public function isTranslatable(): bool
    {
        return false;
    }

    /**
     * The languages that need a value, in place of the first.
     *
     * @internal
     *
     * @return list<string>
     */
    public function neededLocales(): array
    {
        return [];
    }

    /** @internal Whether the form takes the value and no record holds it. */
    public function isInput(): bool
    {
        return $this->related === null && $this->column instanceof Column && ($this->column->isInput || $this->column->isOfAction());
    }

    /** @param RelatedValue<*, *> $value */
    protected function keptBy(RelatedValue $value): static
    {
        /** @var RelatedValue<Model, mixed> $value */
        $this->related = $value;

        return $this;
    }

    protected function setDefault(mixed $value): static
    {
        $this->default = $value;

        return $this;
    }

    /** The default without what a closure works out. */
    protected function fixedDefault(): mixed
    {
        return $this->default === null ? null : $this->toDefault($this->default);
    }

    /** @internal A value of the model's as the browser submits it. */
    public function submitted(mixed $value): mixed
    {
        return $this->encode($this->toDefault($value));
    }

    /** @internal The field whatever its `disabledWhen()` says. */
    public function enabled(): static
    {
        $field = clone $this;
        $field->disabledWhen = null;

        return $field;
    }

    /** A default as the browser submits it. */
    protected function toDefault(mixed $value): mixed
    {
        return enum_value($value);
    }

    /** Whether the value is a list of texts. */
    protected function takesTexts(): bool
    {
        return false;
    }

    /** The value that a text of a URL stands for, or null where it is none of the field's. */
    protected function read(string $text): mixed
    {
        $offered = $this instanceof ChoosesRecords ? $this->relatedRecords() : null;
        if ($offered !== null) {
            $related = new ($offered->model);
            $isNumber = $offered->key === $related->getKeyName() && in_array($related->getKeyType(), ['int', 'integer'], true);

            return ! $isNumber ? $text : (filter_var($text, FILTER_VALIDATE_INT) === false ? null : RecordKey::of((int) $text));
        }

        return match ($this->kind()) {
            ValueKind::Number => match (true) {
                filter_var($text, FILTER_VALIDATE_INT) !== false => RecordKey::of((int) $text),
                default => is_numeric($text) ? $text : null,
            },
            ValueKind::Boolean => filter_var($text, FILTER_VALIDATE_BOOLEAN, FILTER_NULL_ON_FAILURE),
            ValueKind::Json => null,
            default => $text,
        };
    }

    protected function hasDefault(): bool
    {
        return $this->default !== null || $this->defaultUsing !== null;
    }

    protected function cast(): ?string
    {
        return match (true) {
            $this->related !== null => $this->related->cast(),
            $this->column instanceof Column => $this->column->cast(),
            default => ModelCast::of(new ($this->column->model()), $this->column->name()),
        };
    }

    /**
     * Whether it holds a number, which may travel as text.
     *
     * @internal
     */
    public function isNumber(): bool
    {
        return $this->kind() === ValueKind::Number;
    }

    protected function kind(): ?ValueKind
    {
        $cast = $this->cast();

        return $cast === null ? null : ValueKind::ofCast($cast);
    }

    /**
     * @param  list<Slot>  $slots
     * @return list<FieldSlot>|Absent
     */
    private static function slots(array $slots): array|Absent
    {
        return $slots === [] ? Absent::Property : array_map(fn (Slot $slot): FieldSlot => $slot->toSchema(), $slots);
    }

    /** @return list<Operation> */
    private function hiddenOperations(): array
    {
        $others = $this->visibleOn === [] ? [] : array_filter(Operation::cases(), fn (Operation $operation): bool => ! in_array($operation, $this->visibleOn, true));

        return self::add($this->hiddenOn, $others);
    }

    /**
     * @param  list<Operation>  $listed
     * @param  array<Operation>  $added
     * @return list<Operation>
     */
    private static function add(array $listed, array $added): array
    {
        return array_values(array_unique([...$listed, ...$added], SORT_REGULAR));
    }
}
