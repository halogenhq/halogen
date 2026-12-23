<?php

declare(strict_types=1);

namespace Halogen\Form;

use BackedEnum;
use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\CodeKind;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\Relationship;
use Halogen\Schema\Select as Schema;
use Halogen\Schema\SelectOption;
use Halogen\Schema\SelectPosition;
use Halogen\Support\Codes;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Support\Collection;

final class Select extends Field
{
    use TakesOptionGroups, TakesOptions, TakesSeveral {
        TakesOptions::rules as private optionRules;
    }

    private ?Codes $codes = null;

    /** @var array<string> */
    private array $descriptions = [];

    /** @var array<Icon|CustomIcon> */
    private array $icons = [];

    private bool $isMultiple = false;

    private bool $isSearchable = false;

    private bool $isPreloaded = false;

    private bool $isReorderable = false;

    private bool $hasSelectablePlaceholder = true;

    private ?string $emptyMessage = null;

    private ?SelectPosition $position = null;

    private ?string $prefix = null;

    private ?string $suffix = null;

    private Icon|CustomIcon|null $prefixIcon = null;

    private Icon|CustomIcon|null $suffixIcon = null;

    // Whether the host named codes on a select that has none.
    private bool $isCodeless = false;

    /**
     * Give it its `options()` or its `optionGroups()`.
     *
     * @param  Column<Model, string|int|float|BackedEnum|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /**
     * Offers the cases of the enum that the model casts the column to, with the icons that they have.
     *
     * @param  Column<Model, BackedEnum|array<array-key, BackedEnum>|Collection<covariant array-key, covariant BackedEnum>>  $column
     */
    public static function enum(Column $column): self
    {
        $field = self::ofEnum($column);
        $field->icons = $field->enumIcons();

        return $field;
    }

    /**
     * Offers yes and no.
     *
     * @param  Column<Model, bool>  $column
     */
    public static function boolean(Column $column): self
    {
        return self::ofBoolean($column);
    }

    /** @param RelatedColumn<BelongsTo<covariant Model, covariant Model>, string> $title */
    public static function relationship(RelatedColumn $title): self
    {
        return new self($title);
    }

    /**
     * Offers the time zones of the IANA database, such as `Asia/Ho_Chi_Minh`.
     *
     * @param  Column<Model, string|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public static function timeZone(Column $column): self
    {
        return self::ofCodes($column, CodeKind::TimeZone);
    }

    /**
     * Offers the countries of ISO 3166-1, such as `VN`.
     *
     * @param  Column<Model, string|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public static function country(Column $column): self
    {
        return self::ofCodes($column, CodeKind::Country);
    }

    /**
     * Offers the currencies of ISO 4217, such as `VND`.
     *
     * @param  Column<Model, string|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public static function currency(Column $column): self
    {
        return self::ofCodes($column, CodeKind::Currency);
    }

    /**
     * Offers the languages of two letters, such as `vi`. Name others, such as `pt-BR`, with `only()`.
     *
     * @param  Column<Model, string|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public static function language(Column $column): self
    {
        return self::ofCodes($column, CodeKind::Language);
    }

    /** The codes that a select of a standard's offers, in this order. */
    public function only(string $code, string ...$others): self
    {
        $this->isCodeless = $this->codes === null;
        $this->codes = $this->codes?->only(array_values([$code, ...$others]));

        return $this;
    }

    /** The codes that stand above the others. */
    public function preferred(string $code, string ...$others): self
    {
        $this->isCodeless = $this->codes === null;
        $this->codes = $this->codes?->preferred(array_values([$code, ...$others]));

        return $this;
    }

    /** What the create page starts with, which is several values with `multiple()`. */
    public function default(string|int|bool|BackedEnum ...$values): self
    {
        return $this->setDefaults($values);
    }

    /** Chooses several, which a list of the model holds. */
    public function multiple(): self
    {
        $this->isMultiple = true;

        return $this;
    }

    /** The user types to narrow the options. */
    public function searchable(): self
    {
        $this->isSearchable = true;

        return $this;
    }

    /** Loads the first related records with the form rather than when the select opens. */
    public function preload(): self
    {
        $this->isPreloaded = true;

        return $this;
    }

    /** The user moves the values that they chose. */
    public function reorderable(): self
    {
        $this->isReorderable = true;

        return $this;
    }

    /** @param array<string> $descriptions By the option's value. */
    public function descriptions(array $descriptions): self
    {
        $this->descriptions = array_replace($this->descriptions, $descriptions);

        return $this;
    }

    /** @param array<Icon|CustomIcon> $icons By the option's value. */
    public function icons(array $icons): self
    {
        $this->icons = array_replace($this->icons, $icons);

        return $this;
    }

    /** Leaves no way back to an empty select. */
    public function withoutSelectablePlaceholder(): self
    {
        $this->hasSelectablePlaceholder = false;

        return $this;
    }

    /** What the list shows where no option matches the search. */
    public function emptyMessage(string $message): self
    {
        $this->emptyMessage = $message;

        return $this;
    }

    public function position(SelectPosition $position): self
    {
        $this->position = $position;

        return $this;
    }

    public function prefix(string $prefix): self
    {
        $this->prefix = $prefix;

        return $this;
    }

    public function suffix(string $suffix): self
    {
        $this->suffix = $suffix;

        return $this;
    }

    public function prefixIcon(Icon|CustomIcon $icon): self
    {
        $this->prefixIcon = $icon;

        return $this;
    }

    public function suffixIcon(Icon|CustomIcon $icon): self
    {
        $this->suffixIcon = $icon;

        return $this;
    }

    public function accepts(): array
    {
        return match (true) {
            $this->isRelationship() => [ValueKind::Text],
            $this->isMultiple => [ValueKind::Json],
            $this->isBoolean => [ValueKind::Boolean],
            $this->codes !== null => [ValueKind::Text],
            default => [ValueKind::Text, ValueKind::Number],
        };
    }

    /** The column, or the relationship's foreign key. */
    public function name(): string
    {
        return $this->isRelationship() ? $this->title()->belongsTo()->getForeignKeyName() : parent::name();
    }

    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            boolean: $this->isBoolean ?: Absent::Property,
            disabledOptions: $this->codes === null ? $this->shownDisabled() : Absent::Property,
            emptyMessage: $this->emptyMessage ?? Absent::Property,
            maxItems: $this->maxItems ?? Absent::Property,
            minItems: $this->minItems ?? Absent::Property,
            multiple: $this->isMultiple ?: Absent::Property,
            nullable: $this->isNullable ?: Absent::Property,
            optionGroups: $this->shownGroups(),
            options: $this->shownOptions(),
            optionsSource: $this->codes?->source() ?? Absent::Property,
            position: $this->position ?? Absent::Property,
            prefix: $this->prefix ?? Absent::Property,
            prefixIcon: $this->prefixIcon ?? Absent::Property,
            relationship: $this->isRelationship() ? new Relationship(titleAttribute: $this->column->name(), preload: $this->isPreloaded ?: Absent::Property) : Absent::Property,
            reorderable: $this->isReorderable ?: Absent::Property,
            searchable: $this->isSearchable || $this->codes?->offersAll() ?: Absent::Property,
            suffix: $this->suffix ?? Absent::Property,
            suffixIcon: $this->suffixIcon ?? Absent::Property,
            withoutSelectablePlaceholder: $this->hasSelectablePlaceholder ? Absent::Property : true,
        );
    }

    public function rules(): array
    {
        return $this->isRelationship() ? [] : $this->optionRules();
    }

    public function mayWriteNull(): bool
    {
        return ($this->isNullable || $this->isRelationship()) && parent::mayWriteNull();
    }

    public function problems(): array
    {
        if ($this->isRelationship()) {
            $isFixed = $this->options !== null || $this->optionGroups !== [] || $this->isMultiple;

            return $isFixed ? ["offers its relationship's records, one of them: drop `options()`, `optionGroups()` and `multiple()`."] : [];
        }

        return [
            ...$this->optionProblems(['descriptions' => $this->descriptions, 'icons' => $this->icons]),
            ...($this->codes?->problems() ?? []),
            ...array_keys(array_filter([
                'offers the codes of a standard: name those that it offers with `only()`, and drop `options()`, `optionGroups()` and what disables one.' => $this->codes !== null
                    && ($this->options !== null || $this->optionGroups !== [] || $this->disabledOptions !== [] || $this->disabledOptionsUsing !== null),
                'names codes and offers none: start it with `Select::country()` or another standard\'s constructor.' => $this->isCodeless,
                'counts or moves the values that it chooses, and it chooses one: call `multiple()`.' => ! $this->isMultiple
                    && ($this->minItems !== null || $this->maxItems !== null || $this->isReorderable),
            ])),
        ];
    }

    /** @internal */
    public function isRelationship(): bool
    {
        return $this->column instanceof RelatedColumn;
    }

    /**
     * @internal
     *
     * @return RelatedColumn<*, mixed>
     */
    public function title(): RelatedColumn
    {
        assert($this->column instanceof RelatedColumn);

        return $this->column;
    }

    protected function isMultiple(): bool
    {
        return $this->isMultiple;
    }

    /** @param Column<Model, mixed> $column */
    private static function ofCodes(Column $column, CodeKind $kind): self
    {
        $field = new self($column);
        $field->codes = new Codes($kind);

        return $field;
    }

    /** @return list<string|int> */
    private function values(): array
    {
        return match (true) {
            $this->codes !== null => $this->codes->accepted(),
            $this->isBoolean => ['true', 'false'],
            default => array_keys($this->grouped()),
        };
    }

    /** @return list<string|Closure> */
    private function countRules(): array
    {
        return $this->isMultiple ? $this->listRules() : [];
    }

    private function option(string $label, string $value): SelectOption
    {
        return new SelectOption(
            $label,
            $value,
            description: $this->descriptions[$value] ?? Absent::Property,
            icon: $this->icons[$value] ?? Absent::Property,
        );
    }
}
