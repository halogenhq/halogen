<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\Relationship;
use Halogen\Schema\TreeSelect as Schema;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/**
 * Chooses a related record in the tree that its model's records form.
 *
 * @template TRelated of Model = Model
 */
final class TreeSelect extends Field implements ChoosesRecords
{
    use TakesNull;

    private OptionSettings $settings;

    /** @var RelatedColumn<*, mixed> */
    public private(set) RelatedColumn $parent;

    private bool $isExpanded = false;

    /**
     * Takes the title that labels a record, and the related model's column that holds the key of the record above it, as
     * `TreeSelect::relationship($product->category->name, $product->category->parent_id)` does.
     *
     * @template T of Model
     *
     * @param  RelatedColumn<BelongsTo<T, covariant Model>, string>  $title
     * @param  RelatedColumn<BelongsTo<T, covariant Model>, mixed>  $parent
     * @return self<T>
     */
    public static function relationship(RelatedColumn $title, RelatedColumn $parent): self
    {
        /** @var self<T> $field */
        $field = new self($title);
        $field->parent = $parent;
        $field->settings = new OptionSettings(1000);

        return $field;
    }

    /** What the create page starts with, by its key. */
    public function default(string|int $key): static
    {
        return $this->setDefault((string) $key);
    }

    /**
     * Narrows the related records that the user reaches, for the options and for what a write takes.
     *
     * @param  Closure(Builder<TRelated>): Builder<TRelated>  $query
     */
    public function queryUsing(Closure $query): static
    {
        $this->settings->query = $query;

        return $this;
    }

    /** How many records the tree has at most, the first by title, which are 1000 unless set. */
    public function optionsLimit(int $limit): static
    {
        $this->settings->limit = $limit;

        return $this;
    }

    /** Leaves out the record that the form edits and what stands under it, where a model relates to itself. */
    public function ignoreRecord(): static
    {
        $this->settings->ignoresRecord = true;

        return $this;
    }

    /** Opens every branch rather than those that lead to the chosen record. */
    public function expanded(): static
    {
        $this->isExpanded = true;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Text];
    }

    /** The relationship's foreign key. */
    public function name(): string
    {
        assert($this->column instanceof RelatedColumn);

        return $this->column->belongsTo()->getForeignKeyName();
    }

    public function relatedRecords(?string $type = null): OfferedRecords
    {
        assert($this->column instanceof RelatedColumn);

        return OfferedRecords::of($this->column, $this->settings, $this->parent->name());
    }

    public function link(): ?Link
    {
        return null;
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            new Relationship($this->column->name(), ignoreRecord: $this->settings->ignoresRecord ?: Absent::Property, preload: true),
            expanded: $this->isExpanded ?: Absent::Property,
            nullable: $this->isNullable ?: Absent::Property,
        );
    }

    /** @internal */
    public function validationRules(): array
    {
        return [];
    }

    /** @internal */
    public function problems(): array
    {
        assert($this->column instanceof RelatedColumn);

        return array_keys(array_filter([
            "nests its records by a column of {$this->parent->relation()}: name one of {$this->column->relation()}." => $this->parent->relation() !== $this->column->relation() || $this->parent->model() !== $this->column->model(),
            'loads no options: give `optionsLimit()` one at least.' => $this->settings->limit < 1,
        ]));
    }

    protected function needsChoice(): bool
    {
        return ! $this->isNullable;
    }
}
