<?php

declare(strict_types=1);

namespace Halogen\Http;

use Illuminate\Database\Eloquent\Model;

/**
 * What a save did to one related record, or to one row of a join table, that a form edits as an item.
 *
 * @internal
 */
final readonly class SavedItem
{
    /**
     * @param  int|string  $key  As the form holds it.
     * @param  Model|null  $before  The row as it was, or null for one that the save created.
     * @param  Model|null  $after  Null for one that it deleted.
     * @param  array<string, SavedItems>  $lists  The item's own lists that changed.
     */
    public function __construct(public int|string $key, public ?Model $before, public ?Model $after, public array $lists = []) {}

    /** The item of a row that the save left as it was. */
    public static function kept(int|string $key, Model $row): self
    {
        return new self($key, $row, $row);
    }

    public function hasChanged(): bool
    {
        return $this->before !== $this->after || $this->lists !== [];
    }
}
