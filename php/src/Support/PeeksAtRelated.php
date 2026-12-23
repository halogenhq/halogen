<?php

declare(strict_types=1);

namespace Halogen\Support;

use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\RelatedColumn;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasOne;
use Illuminate\Database\Eloquent\Relations\MorphOne;

/** Shows more of a related record in a card that opens over the page. */
trait PeeksAtRelated
{
    /** @internal */
    public private(set) bool $peeks = false;

    /**
     * @internal
     *
     * @var list<string> The names of the entries that the card shows, or none for the whole infolist.
     */
    public private(set) array $peeked = [];

    /** @var class-string<Model>|null */
    private ?string $peekedModel = null;

    /** Opens a card with the infolist of the related record's own resource, for a user who may view the record. */
    public function peek(): static
    {
        [$this->peeks, $this->peeked, $this->peekedModel] = [true, [], null];

        return $this;
    }

    /**
     * Opens a card with these entries of that infolist alone, in their order. One that no column holds goes by its name, such
     * as `orders_count`.
     *
     * @template TModel of Model
     *
     * @param  class-string<TModel>  $model  The related record's.
     * @param  Closure(Columns<TModel>): list<ModelColumn<*, mixed>|RelatedColumn<*, mixed>|string>  $entries
     */
    public function peekUsing(string $model, Closure $entries): static
    {
        $this->peeks = true;
        $this->peekedModel = $model;
        $this->peeked = array_map(fn (ModelColumn|RelatedColumn|string $entry): string => match (true) {
            is_string($entry) => $entry,
            $entry instanceof RelatedColumn => "{$entry->relation()}__{$entry->name()}",
            default => $entry->name(),
        }, $entries(new Columns($model)));

        return $this;
    }

    /** @return list<string> */
    private function peekProblems(): array
    {
        if (! $this->peeks) {
            return [];
        }
        $source = $this->column;
        $isOfOne = $source instanceof RelatedColumn && array_any([BelongsTo::class, HasOne::class, MorphOne::class], fn (string $kind): bool => is_a((string) $source->relationType(), $kind, true));

        return array_keys(array_filter([
            'peeks at no related record: peek() and peekUsing() need a column of a relation to one record.' => ! $isOfOne,
            'chooses what it peeks at of another model than the related record\'s.' => $isOfOne && $this->peekedModel !== null && $source->holder()::class !== $this->peekedModel,
        ]));
    }
}
