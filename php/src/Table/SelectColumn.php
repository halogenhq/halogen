<?php

declare(strict_types=1);

namespace Halogen\Table;

use BackedEnum;
use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\CardRole;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\Relationship;
use Halogen\Schema\SelectColumn as Schema;
use Halogen\Schema\SelectOption;
use Halogen\Support\EnumLabels;
use Illuminate\Database\Eloquent\Model;

/** A select in each row. */
final class SelectColumn extends EditableColumn
{
    /** @var array<string>|null */
    private ?array $options = null;

    private bool $isOfEnum = false;

    /** @var RelatedColumn<*, mixed>|null */
    private ?RelatedColumn $title = null;

    /** @var list<string> */
    private array $disabledOptions = [];

    private ?Closure $disabledOptionsUsing = null;

    private ?string $placeholder = null;

    private bool $isNullable = false;

    private bool $searchesOptions = false;

    private bool $clearsChoice = true;

    /** @param ModelColumn<Model, string|int|BackedEnum> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /**
     * Offers the cases of the enum that the model casts the column to.
     *
     * @param  ModelColumn<Model, BackedEnum>  $column
     */
    public static function enum(ModelColumn $column): self
    {
        $select = new self($column);
        $select->isOfEnum = true;
        $select->options = EnumLabels::ofColumn($column);

        return $select;
    }

    /**
     * Chooses the related record that the row belongs to, from those that the form's field offers: `$post->category->name`.
     *
     * @param  RelatedColumn<*, mixed>  $title
     */
    public static function relationship(RelatedColumn $title): self
    {
        $select = new self($title->foreignKey());
        $select->title = $title;
        $select->searchesOptions = true;

        return $select;
    }

    /** @param array<string> $options The labels, by the value that the column holds. */
    public function options(array $options): self
    {
        $this->options = array_replace($this->options ?? [], $options);

        return $this;
    }

    /** Shows the options without offering them. */
    public function disabledOptions(string|int|BackedEnum ...$values): self
    {
        $this->disabledOptions = [...$this->disabledOptions, ...array_map(fn (string|int|BackedEnum $value): string => (string) ($value instanceof BackedEnum ? $value->value : $value), array_values($values))];

        return $this;
    }

    /**
     * Decides on each request which options the user can't choose.
     *
     * @param  Closure(string): bool  $disabled
     */
    public function disabledOptionsUsing(Closure $disabled): self
    {
        $this->disabledOptionsUsing = $disabled;

        return $this;
    }

    /** Lets the user clear the choice, which writes null. */
    public function nullable(): self
    {
        $this->isNullable = true;

        return $this;
    }

    /**
     * The color of a swatch before each choice, or null for none.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): (Color|CustomColor|null)  $color
     */
    public function colorUsing(Closure $color): self
    {
        $this->cellColor = $color;

        return $this;
    }

    /** Clears the choice of no record that has one, whose column may still hold null. */
    public function withoutSelectablePlaceholder(): self
    {
        $this->clearsChoice = false;

        return $this;
    }

    public function searchableOptions(): self
    {
        $this->searchesOptions = true;

        return $this;
    }

    public function placeholder(string $placeholder): self
    {
        $this->placeholder = $placeholder;

        return $this;
    }

    /**
     * @internal The one whose records it chooses from.
     */
    public function relation(): ?string
    {
        return $this->title?->relation();
    }

    /** @internal */
    public function takes(mixed $value): bool
    {
        if ($value === null || $value === '') {
            return $this->isNullable && $this->clearsChoice;
        }

        return $this->title !== null || is_scalar($value) && array_key_exists((string) $value, $this->options ?? []) && ! in_array((string) $value, $this->disabledValues(), true);
    }

    public function accepts(): array
    {
        return [ValueKind::Text, ValueKind::Number];
    }

    /** @internal */
    public function problems(): array
    {
        $unknown = array_diff($this->disabledOptions, array_map(strval(...), array_keys($this->options ?? [])));

        return [...parent::problems(), ...array_keys(array_filter([
            'needs a column that the model casts to a backed enum.' => $this->isOfEnum && $this->options === null,
            'offers nothing: call options().' => ! $this->isOfEnum && $this->title === null && $this->options === null,
            'chooses a related record, which needs a belongs-to relation.' => $this->title !== null && ! $this->title->isBelongsTo(),
            'offers the related records: drop options() and disabledOptions().' => $this->title !== null && ($this->options !== null || $this->disabledOptions !== [] || $this->disabledOptionsUsing !== null),
            'disables ['.implode('], [', $unknown)."], which it doesn't offer." => $unknown !== [],
        ]))];
    }

    /** @internal */
    public function toSchema(CardRole|Absent $card): Schema
    {
        return new Schema(
            $this->base($card),
            disabledOptions: $this->disabledValues() ?: Absent::Property,
            nullable: $this->isNullable ?: Absent::Property,
            options: $this->title !== null ? Absent::Property : array_map(fn (string $label, int|string $value): SelectOption => new SelectOption($label, (string) $value), array_values($this->options ?? []), array_keys($this->options ?? [])),
            placeholder: $this->placeholder ?? Absent::Property,
            relationship: $this->title === null ? Absent::Property : new Relationship($this->title->name()),
            searchableOptions: $this->searchesOptions ?: Absent::Property,
            withoutOptimistic: $this->shownWithoutOptimistic(),
            withoutSelectablePlaceholder: ! $this->clearsChoice ?: Absent::Property,
        );
    }

    /** @return list<string> */
    private function disabledValues(): array
    {
        return array_values(array_filter(
            array_map(strval(...), array_keys($this->options ?? [])),
            fn (string $value): bool => in_array($value, $this->disabledOptions, true) || $this->disabledOptionsUsing !== null && ($this->disabledOptionsUsing)($value),
        ));
    }
}
