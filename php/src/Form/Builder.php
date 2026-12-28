<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Http\Catalog;
use Halogen\Schema\Absent;
use Halogen\Schema\Builder as Schema;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

/** A list of blocks of several types, each with a form of its own. A column of the model holds each as its type and data. */
final class Builder extends ListField
{
    /** @var list<BuilderBlock<covariant Input>> */
    private array $blocks = [];

    private bool $isSearchable = false;

    private bool $hasBlockIcons = false;

    private bool $hasBlockPreviews = false;

    /** @param Column<Model|Input, array<array-key, mixed>|Collection<covariant array-key, covariant mixed>> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /**
     * The types that the picker offers, in order.
     *
     * @param  list<BuilderBlock<covariant Input>>  $blocks
     */
    public function blocks(array $blocks): self
    {
        $this->blocks = [...$this->blocks, ...$blocks];

        return $this;
    }

    /** Filters the picker by label as the user types. */
    public function searchable(): self
    {
        $this->isSearchable = true;

        return $this;
    }

    /** Shows a type's icon in each block's heading, as the picker does. */
    public function blockIcons(): self
    {
        $this->hasBlockIcons = true;

        return $this;
    }

    /** Shows each block's values until the user edits it. */
    public function blockPreviews(): self
    {
        $this->hasBlockPreviews = true;

        return $this;
    }

    public function itemForms(): array
    {
        return array_map(fn (BuilderBlock $block): ItemForm => $block->form(), $this->blocks);
    }

    /** @internal */
    public function itemForm(mixed $item): ?ItemForm
    {
        $type = is_array($item) && is_array($item['data'] ?? []) ? $item['type'] ?? null : null;

        return array_find($this->blocks, fn (BuilderBlock $block): bool => $block->name === $type)?->form();
    }

    public function validationRules(): array
    {
        return [...parent::validationRules(), function (string $attribute, mixed $value, Closure $fail): void {
            foreach ($this->blocks as $block) {
                $count = count(array_filter(is_array($value) ? $value : [], fn (mixed $item): bool => is_array($item) && ($item['type'] ?? null) === $block->name));
                if ($block->maxItems !== null && $count > $block->maxItems) {
                    $fail(Catalog::current()->choice('validation.max_blocks', $block->maxItems, ['attribute' => $this->attribute(), 'max' => $block->maxItems, 'label' => $block->resolvedLabel()]));
                }
            }
        }];
    }

    public function problems(): array
    {
        $names = array_map(fn (BuilderBlock $block): string => $block->name, $this->blocks);

        return [...parent::problems(), ...array_keys(array_filter([
            'offers no blocks().' => $this->blocks === [],
            'has two blocks ['.implode('], [', array_unique(array_diff_key($names, array_unique($names)))).'], which the stored ones couldn\'t tell apart.' => count(array_unique($names)) < count($names),
            'has a block whose name is more than letters, digits, dashes and underscores.' => array_any($names, fn (string $name): bool => preg_match('/^[A-Za-z0-9_-]+$/D', $name) !== 1),
            'takes a count under zero for a block.' => array_any($this->blocks, fn (BuilderBlock $block): bool => $block->maxItems !== null && $block->maxItems < 0),
        ]))];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            array_map(fn (BuilderBlock $block) => $block->toSchema(), $this->blocks),
            ...$this->listSchema(),
            blockIcons: $this->hasBlockIcons ?: Absent::Property,
            blockPreviews: $this->hasBlockPreviews ?: Absent::Property,
            searchable: $this->isSearchable ?: Absent::Property,
        );
    }
}
