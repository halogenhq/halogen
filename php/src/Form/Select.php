<?php

declare(strict_types=1);

namespace Halogen\Form;

use BackedEnum;
use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\CodeKind;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\OptionModals;
use Halogen\Schema\Relationship;
use Halogen\Schema\Select as Schema;
use Halogen\Schema\SelectOption;
use Halogen\Schema\SelectPosition;
use Halogen\Support\Codes;
use Halogen\Support\WithoutIcons;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Support\Collection;

/** @template TRelated of Model = Model */
final class Select extends Field implements ChoosesRecords, OpensRecords
{
    /** @use OffersRecords<TRelated> */
    use FindsOptions, OffersRecords, TakesOptionGroups, TakesOptions, TakesSeveral, WithoutIcons {
        TakesOptions::validationRules as private optionRules;
        TakesOptions::dehydrate as private dehydrateOption;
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

    private ?int $searchDebounce = null;

    private bool $isLink = false;

    /** @var array{class-string<Model>, string}|null The model whose records the field offers without a relation, and its title. */
    private ?array $offered = null;

    private bool $hasDistinctSiblingOptions = false;

    /** @var array<string, mixed> */
    private array $pivotData = [];

    private ?OptionModals $modals = null;

    // What an item of a join row's holds its related record's key under.
    private ?string $rowKey = null;

    private ?Field $pair = null;

    // Whether the host named codes on a select that has none.
    private bool $isCodeless = false;

    /**
     * Give it its `options()` or its `optionGroups()`.
     *
     * @param  Column<Model|Input, string|int|float|BackedEnum|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /**
     * Offers the cases of the enum that the model casts the column to, with the icons that they have.
     *
     * @param  Column<Model|Input, BackedEnum|array<array-key, BackedEnum>|Collection<covariant array-key, covariant BackedEnum>>  $column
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
     * @param  Column<Model|Input, bool>  $column
     */
    public static function boolean(Column $column): self
    {
        return self::ofBoolean($column);
    }

    /**
     * Offers the related records that the user lists in their own resource, by the title.
     *
     * @template T of Model
     *
     * @param  RelatedColumn<BelongsTo<T, covariant Model>, string>  $title
     * @return self<T>
     */
    public static function relationship(RelatedColumn $title): self
    {
        /** @var self<T> $field */
        $field = new self($title);

        return $field;
    }

    /**
     * Offers the records of a model that the user lists in their own resource, by the title, for a value that no relation
     * reads, such as an action's or an item's:
     *
     *     Select::records($story->post_id, Post::class, fn (Columns $post) => $post->title)
     *
     * @template T of Model
     *
     * @param  Column<Model|Input, string|int|null>  $column
     * @param  class-string<T>  $model
     * @param  Closure(Columns<T>): Column<T, mixed>  $title
     * @return self<T>
     */
    public static function records(Column $column, string $model, Closure $title): self
    {
        /** @var self<T> $field */
        $field = new self($column);
        $field->offered = [$model, $title(new Columns($model))->name()];

        return $field;
    }

    /**
     * Chooses several related records, whose rows of the join table a write adds and removes.
     *
     * @template T of Model
     *
     * @param  RelatedColumn<BelongsToMany<T, covariant Model, *, *>, string>  $title
     * @return self<T>
     */
    public static function belongsToMany(RelatedColumn $title): self
    {
        /** @var self<T> $field */
        $field = new self($title);
        $field->isLink = true;
        $field->isMultiple = true;

        return $field;
    }

    /**
     * @internal The related record of one row of a join table.
     *
     * @param  RelatedColumn<*, mixed>  $title
     * @return self<Model>
     */
    public static function ofJoinRow(RelatedColumn $title): self
    {
        /** @var self<Model> $field */
        $field = new self($title);
        $field->rowKey = $title->keyName();

        return $field;
    }

    /**
     * Offers the time zones of the IANA database, such as `Asia/Ho_Chi_Minh`.
     *
     * @param  Column<Model|Input, string|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public static function timeZone(Column $column): self
    {
        return self::ofCodes($column, CodeKind::TimeZone);
    }

    /**
     * Offers the countries of ISO 3166-1, such as `VN`.
     *
     * @param  Column<Model|Input, string|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public static function country(Column $column): self
    {
        return self::ofCodes($column, CodeKind::Country);
    }

    /**
     * Offers the currencies of ISO 4217, such as `VND`.
     *
     * @param  Column<Model|Input, string|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public static function currency(Column $column): self
    {
        return self::ofCodes($column, CodeKind::Currency);
    }

    /**
     * Offers the languages of two letters, such as `vi`. Name others, such as `pt-BR`, with `only()`.
     *
     * @param  Column<Model|Input, string|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public static function language(Column $column): self
    {
        return self::ofCodes($column, CodeKind::Language);
    }

    /** The codes that a select of a standard's offers, in this order. */
    public function only(string $code, string ...$others): static
    {
        $this->isCodeless = $this->codes === null;
        $this->codes = $this->codes?->only(array_values([$code, ...$others]));

        return $this;
    }

    /** The codes that stand above the others. */
    public function preferred(string $code, string ...$others): static
    {
        $this->isCodeless = $this->codes === null;
        $this->codes = $this->codes?->preferred(array_values([$code, ...$others]));

        return $this;
    }

    /** What the create page starts with, which is several values with `multiple()`. */
    public function default(string|int|bool|BackedEnum ...$values): static
    {
        return $this->setDefaults($values);
    }

    /** Chooses several, which a list of the model holds. */
    public function multiple(): static
    {
        $this->isMultiple = true;

        return $this;
    }

    /** The user types to narrow the options. */
    public function searchable(): static
    {
        $this->isSearchable = true;

        return $this;
    }

    /** How many milliseconds to wait after a keystroke before the server searches. */
    public function searchDebounce(int $milliseconds): static
    {
        $this->searchDebounce = $milliseconds;

        return $this;
    }

    /** Leaves out the record that the form edits, where a model relates to itself. */
    public function ignoreRecord(): static
    {
        $this->settings('ignoreRecord')->ignoresRecord = true;

        return $this;
    }

    /** Disables the options that another item of the list chose, and refuses one that an earlier item has. */
    public function distinctSiblingOptions(): static
    {
        $this->hasDistinctSiblingOptions = true;

        return $this->distinct();
    }

    /** @param array<string, mixed> $values What each row of the join table holds, of those that a write adds and keeps. */
    public function pivotData(array $values): static
    {
        $this->pivotData = $values;

        return $this;
    }

    /** Loads the first related records with the form rather than when the select opens. */
    public function preload(): static
    {
        $this->isPreloaded = true;

        return $this;
    }

    /** The user moves the values that they chose. */
    public function reorderable(): static
    {
        $this->isReorderable = true;

        return $this;
    }

    /** @param array<string> $descriptions By the option's value. */
    public function descriptions(array $descriptions): static
    {
        $this->descriptions = array_replace($this->descriptions, $descriptions);

        return $this;
    }

    /** @param array<Icon|CustomIcon> $icons By the option's value. */
    public function icons(array $icons): static
    {
        $this->icons = array_replace($this->icons, $icons);

        return $this;
    }

    /** Leaves no way back to an empty select. */
    public function withoutSelectablePlaceholder(): static
    {
        $this->hasSelectablePlaceholder = false;

        return $this;
    }

    /** What the list shows where no option matches the search. */
    public function emptyMessage(string $message): static
    {
        $this->emptyMessage = $message;

        return $this;
    }

    public function position(SelectPosition $position): static
    {
        $this->position = $position;

        return $this;
    }

    public function prefix(string $prefix): static
    {
        $this->prefix = $prefix;

        return $this;
    }

    public function suffix(string $suffix): static
    {
        $this->suffix = $suffix;

        return $this;
    }

    public function prefixIcon(Icon|CustomIcon $icon): static
    {
        $this->prefixIcon = $icon;

        return $this;
    }

    public function suffixIcon(Icon|CustomIcon $icon): static
    {
        $this->suffixIcon = $icon;

        return $this;
    }

    public function accepts(): array
    {
        return match (true) {
            $this->column instanceof RelatedColumn => [ValueKind::Text],
            $this->isMultiple => [ValueKind::Json],
            $this->isBoolean => [ValueKind::Boolean],
            $this->codes !== null => [ValueKind::Text],
            default => [ValueKind::Text, ValueKind::Number],
        };
    }

    /** The column, the relationship's foreign key or the name of a many-to-many relation. */
    public function name(): string
    {
        return match (true) {
            ! $this->column instanceof RelatedColumn => parent::name(),
            $this->rowKey !== null => $this->rowKey,
            $this->isLink => $this->column->relation(),
            default => $this->column->belongsTo()->getForeignKeyName(),
        };
    }

    public function relatedRecords(?string $type = null): ?OfferedRecords
    {
        return match (true) {
            $this->column instanceof RelatedColumn => OfferedRecords::of($this->column, $this->settings()),
            $this->offered !== null => new OfferedRecords($this->offered[0], (new $this->offered[0])->getKeyName(), $this->offered[1], $this->settings()),
            default => null,
        };
    }

    public function link(): ?Link
    {
        return $this->column instanceof RelatedColumn && $this->isLink ? new Link($this->column->relation(), $this->maxItemsForProcessing, $this->pivotData) : null;
    }

    /** @internal Whether the other field's value needs one of this one's beside it. */
    public function pairWith(Field $other): void
    {
        $this->pair = $other;
    }

    /** @internal */
    public function dependsOn(): array
    {
        return [...$this->parentsOfOptions(), ...($this->pair === null ? [] : [$this->pair->name()])];
    }

    public function grant(Closure $grant): void
    {
        $offered = $this->relatedRecords();
        $this->modals = $offered === null ? null : $grant($this, $offered);
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            boolean: $this->isBoolean ?: Absent::Property,
            createOptionForm: $this->modals->createOptionForm ?? Absent::Property,
            disabledOptions: $this->codes === null ? $this->shownDisabled() : Absent::Property,
            distinctSiblingOptions: $this->hasDistinctSiblingOptions ?: Absent::Property,
            editOptionForm: $this->modals->editOptionForm ?? Absent::Property,
            emptyMessage: $this->emptyMessage ?? Absent::Property,
            maxItems: $this->maxItems ?? Absent::Property,
            minItems: $this->minItems ?? Absent::Property,
            multiple: $this->isMultiple ?: Absent::Property,
            nullable: $this->isNullable ?: Absent::Property,
            optionGroups: $this->shownGroups(),
            options: $this->shownOptions(),
            optionsFrom: $this->parentNames(),
            optionsSource: $this->codes?->source() ?? Absent::Property,
            position: $this->position ?? Absent::Property,
            prefix: $this->prefix ?? Absent::Property,
            prefixIcon: $this->prefixIcon ?? Absent::Property,
            relationship: $this->shownRelationship(),
            reorderable: $this->isReorderable ?: Absent::Property,
            searchDebounce: $this->searchDebounce ?? Absent::Property,
            searchResults: $this->searchResultsUsing !== null ?: Absent::Property,
            searchable: $this->isSearchable || $this->searchResultsUsing !== null || $this->codes?->offersAll() ?: Absent::Property,
            suffix: $this->suffix ?? Absent::Property,
            suffixIcon: $this->suffixIcon ?? Absent::Property,
            tableSelect: $this->modals->tableSelect ?? Absent::Property,
            withoutSelectablePlaceholder: $this->hasSelectablePlaceholder ? Absent::Property : true,
        );
    }

    /** @internal */
    public function validationRules(): array
    {
        return match (true) {
            $this->isLink => $this->listRules(),
            $this->isRelationship() => [],
            $this->findsOptions() => [...($this->isMultiple ? $this->listRules() : $this->presence())],
            default => $this->optionRules(),
        };
    }

    /** @internal */
    public function rulesBeside(SubmittedForm $form): array
    {
        $other = $this->pair;

        return [...parent::rulesBeside($form), ...($other !== null && filled($form->values->get($other->name())) ? [new RequiredWith($other->attribute())] : [])];
    }

    /** @internal */
    public function choiceRules(SubmittedForm $form): array
    {
        return $this->findsOptions() ? [$this->found($form)] : [];
    }

    /** @internal */
    public function dehydrate(mixed $value): mixed
    {
        $keys = is_array($value) ? array_values(array_unique(array_map(self::text(...), $value))) : $value;

        return $this->isLink || $this->findsOptions() ? $keys : $this->dehydrateOption($value);
    }

    /** @internal */
    public function mayWriteNull(): bool
    {
        return ($this->isNullable || $this->isRelationship()) && parent::mayWriteNull();
    }

    /** @internal */
    public function problems(): array
    {
        $problems = array_keys(array_filter([
            "offers its relationship's records: drop `options()`, `optionGroups()`, what disables one and what finds others." => $this->isRelationship()
                && ($this->options !== null || $this->optionGroups !== [] || $this->disabledOptions !== [] || $this->disabledOptionsUsing !== null || $this->findsOptions()),
            'chooses one related record: start it with `Select::belongsToMany()` to choose several, and drop `multiple()`.' => $this->isRelationship() && ! $this->isLink && $this->isMultiple,
            'chooses no related record, which '.implode(', ', array_map(fn (string $setter): string => "`{$setter}()`", array_keys($this->settings()->called))).' needs: start it with `Select::relationship()`.' => ! $this->isRelationship() && $this->settings()->called !== [],
            "chooses several records, and `editOptionForm()` can't tell which one to edit. Drop it." => $this->isLink && $this->settings()->editsOption,
            'writes no row of a join table for its `pivotData()`: start it with `Select::belongsToMany()`.' => ! $this->isLink && $this->pivotData !== [],
            'loads no options: give `optionsLimit()` one at least.' => $this->settings()->limit < 1,
            'has nothing to `preload()`, which loads related records.' => $this->isPreloaded && ! $this->isRelationship(),
            'counts or moves the values that it chooses, and it chooses one: call `multiple()`.' => ! $this->isMultiple
                && ($this->minItems !== null || $this->maxItems !== null || $this->isReorderable),
            'names codes and offers none: start it with `Select::country()` or another standard\'s constructor.' => $this->isCodeless,
            'offers the codes of a standard: name those that it offers with `only()`, and drop `options()`, `optionGroups()` and what disables one or finds others.' => $this->codes !== null
                && ($this->options !== null || $this->optionGroups !== [] || $this->disabledOptions !== [] || $this->disabledOptionsUsing !== null || $this->findsOptions()),
        ]));

        return match (true) {
            $this->isRelationship() => $problems,
            $this->findsOptions() => [
                ...$problems,
                ...($this->icons === [] || $this->options !== null ? [] : ['finds its options on each request, and `icons()` draws those of fixed ones: drop it.']),
                ...$this->finderProblems(),
            ],
            default => [...$problems, ...$this->optionProblems(['descriptions' => $this->descriptions, 'icons' => $this->icons]), ...($this->codes?->problems() ?? [])],
        };
    }

    /** @internal */
    public function isRelationship(): bool
    {
        return $this->column instanceof RelatedColumn || $this->offered !== null;
    }

    protected function isMultiple(): bool
    {
        return $this->isMultiple;
    }

    private function shownRelationship(): Relationship|Absent
    {
        return ! $this->isRelationship() ? Absent::Property : new Relationship(
            titleAttribute: $this->offered[1] ?? $this->column->name(),
            ignoreRecord: $this->settings()->ignoresRecord ?: Absent::Property,
            preload: $this->isPreloaded ?: Absent::Property,
        );
    }

    /** @param Column<Model|Input, mixed> $column */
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
