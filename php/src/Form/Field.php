<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\BuiltinComponent;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Derive;
use Halogen\Schema\DeriveFrom;
use Halogen\Schema\DeriveTemplate;
use Halogen\Schema\Expr;
use Halogen\Schema\FieldBase;
use Halogen\Schema\Icon;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Support\Name;
use Halogen\Support\Responsive;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

use function Illuminate\Support\enum_value;

abstract class Field
{
    public private(set) ?string $ability = null;

    public private(set) bool $isRequired = false;

    public private(set) bool $isUnique = false;

    /** @var list<Operation> */
    private array $requiredOn = [];

    /** @var list<Operation> */
    private array $disabledOn = [];

    /** @var list<Operation> */
    private array $hiddenOn = [];

    private bool $isDisabled = false;

    private bool $isReadOnly = false;

    private bool $isDehydratedWhenHidden = false;

    private ?Expr $visibleWhen = null;

    private ?Expr $hiddenWhen = null;

    private ?Expr $requiredWhen = null;

    private ?Expr $disabledWhen = null;

    private ?string $label = null;

    private bool $hasHiddenLabel = false;

    private ?string $placeholder = null;

    private ?string $helperText = null;

    private ?string $hint = null;

    private Icon|CustomIcon|null $hintIcon = null;

    private bool $hasAutofocus = false;

    /** @var Map<'full'|int>|null */
    private ?Map $columnSpan = null;

    /** @var Map<int>|null */
    private ?Map $columnStart = null;

    /** @var Map<int>|null */
    private ?Map $columnOrder = null;

    private ?DeriveFrom $deriveFrom = null;

    private mixed $default = null;

    /** @var (Closure(): mixed)|null */
    private ?Closure $defaultUsing = null;

    /** @param Column<Model|Input, mixed>|RelatedColumn<*, mixed> $column */
    final protected function __construct(public readonly Column|RelatedColumn $column) {}

    /** @return list<ValueKind> */
    abstract public function accepts(): array;

    /** @internal */
    abstract public function toSchema(): BuiltinComponent;

    /**
     * @internal
     *
     * @return list<string|Closure>
     */
    abstract public function rules(): array;

    /**
     * The rules that read other fields.
     *
     * @internal
     *
     * @param  array<string, mixed>  $sent
     * @param  array<string, mixed>  $stored
     * @return list<string|Closure|ValidationRule>
     */
    public function rulesBeside(array $sent, array $stored): array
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

    public function placeholder(string $placeholder): static
    {
        $this->placeholder = $placeholder;

        return $this;
    }

    public function helperText(string $text): static
    {
        $this->helperText = $text;

        return $this;
    }

    public function hint(string $hint): static
    {
        $this->hint = $hint;

        return $this;
    }

    public function hintIcon(Icon|CustomIcon $icon): static
    {
        $this->hintIcon = $icon;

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

    public function requiredWhen(Expr $condition): static
    {
        $this->requiredWhen = $condition;

        return $this;
    }

    /** Refuses a value that another record has. */
    public function unique(): static
    {
        $this->isUnique = true;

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

    public function hiddenOn(Operation ...$operations): static
    {
        $this->hiddenOn = self::add($this->hiddenOn, $operations);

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
        $this->ability = $ability;

        return $this;
    }

    public function columnSpan(int $columns): static
    {
        $this->columnSpan = Responsive::counts($columns);

        return $this;
    }

    public function columnSpanFull(): static
    {
        $this->columnSpan = new Map(['default' => 'full']);

        return $this;
    }

    /** @param int|array<string, int> $start One column, or one by the container's size, as in `['default' => 1, 'xl' => 2]`. */
    public function columnStart(int|array $start): static
    {
        $this->columnStart = Responsive::counts($start);

        return $this;
    }

    /** @param int|array<string, int> $order One place, or one by the container's size, as in `['default' => 0, 'xl' => -1]`. */
    public function columnOrder(int|array $order): static
    {
        $this->columnOrder = Responsive::counts($order);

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

    /** The column that the field writes. */
    public function name(): string
    {
        return $this->column->name();
    }

    /** @internal */
    public function resolvedLabel(): string
    {
        return $this->label ?? (new Name($this->column instanceof RelatedColumn ? $this->column->relation() : $this->column->name()))->label();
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
        $default = $this->defaultUsing === null ? $this->default : ($this->defaultUsing)();

        return $default === null ? [] : [$this->name() => $this->toDefault($default)];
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
     * Whether a page leaves the field's value out, as a password's.
     *
     * @internal
     */
    public function isWriteOnly(): bool
    {
        return false;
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
     * The browser's value as the model takes it.
     *
     * @internal
     */
    public function dehydrate(mixed $value): mixed
    {
        return $value;
    }

    /** @internal */
    public function writesOn(Operation $operation): bool
    {
        return ! $this->isDisabled && ! $this->isReadOnly && ! in_array($operation, [...$this->hiddenOn, ...$this->disabledOn], true);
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
        // A blank password on an edit keeps the record's.
        $operations = $this->isWriteOnly() ? [Operation::Create] : [Operation::Create, Operation::Edit];

        return ($this->blank() === null || $this->isWriteOnly()) && ! $this->hasDefault() && $this->requiredWhen === null
            && array_any($operations, fn (Operation $operation): bool => $this->writesOn($operation) && ! $this->requiresOn($operation));
    }

    /**
     * Whether a modal may give the action no value of the field.
     *
     * @internal
     */
    public function mayBeMissing(): bool
    {
        $isAsked = $this->requiresOn(Operation::Create) || $this->defaults() !== [] || $this->blank() !== null;

        return ! $isAsked || ! $this->writesOn(Operation::Create) || $this->ability !== null
            || $this->visibleWhen !== null || $this->hiddenWhen !== null || $this->disabledWhen !== null;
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

    /** @internal */
    public function base(): FieldBase
    {
        $isRequired = $this->requiresOn(Operation::Create) && $this->requiresOn(Operation::Edit);
        $default = $this->defaults();
        $flag = fn (bool $isSet): bool|Absent => $isSet ? true : Absent::Property;

        return new FieldBase(
            label: $this->resolvedLabel(),
            name: $this->name(),
            required: $isRequired,
            autofocus: $flag($this->hasAutofocus),
            columnOrder: $this->columnOrder ?? Absent::Property,
            columnSpan: $this->columnSpan ?? Absent::Property,
            columnStart: $this->columnStart ?? Absent::Property,
            default: $default === [] ? Absent::Property : $this->encode($default[$this->name()]),
            dehydratedWhenHidden: $flag($this->isDehydratedWhenHidden),
            deriveFrom: $this->deriveFrom ?? Absent::Property,
            disabled: $flag($this->isDisabled),
            disabledOn: $this->disabledOn === [] || $this->isDisabled ? Absent::Property : $this->disabledOn,
            disabledWhen: $this->disabledWhen ?? Absent::Property,
            helperText: $this->helperText ?? Absent::Property,
            hiddenLabel: $flag($this->hasHiddenLabel),
            hiddenOn: $this->hiddenOn === [] ? Absent::Property : $this->hiddenOn,
            hiddenWhen: $this->hiddenWhen ?? Absent::Property,
            hint: $this->hint ?? Absent::Property,
            hintIcon: $this->hintIcon ?? Absent::Property,
            placeholder: $this->placeholder ?? Absent::Property,
            readOnly: $flag($this->isReadOnly),
            requiredOn: $isRequired || $this->requiredOn === [] ? Absent::Property : $this->requiredOn,
            requiredWhen: $this->requiredWhen ?? Absent::Property,
            visibleTo: $flag($this->ability !== null),
            visibleWhen: $this->visibleWhen ?? Absent::Property,
        );
    }

    /**
     * The name that a rule's message calls the field.
     *
     * @internal
     */
    public function attribute(): string
    {
        $label = $this->resolvedLabel();

        // `ID` stays as it is.
        return Str::isMatch('/^.\p{Lu}/u', $label) ? $label : Str::lcfirst($label);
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

    /** A default as the browser submits it. */
    protected function toDefault(mixed $value): mixed
    {
        return enum_value($value);
    }

    protected function hasDefault(): bool
    {
        return $this->default !== null || $this->defaultUsing !== null;
    }

    protected function cast(): ?string
    {
        return $this->column instanceof Column ? $this->column->cast() : ModelCast::of(new ($this->column->model()), $this->column->name());
    }

    protected function kind(): ?ValueKind
    {
        $cast = $this->cast();

        return $cast === null ? null : ValueKind::ofCast($cast);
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
