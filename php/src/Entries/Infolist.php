<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Halogen\Schema\Infolist as Schema;
use Halogen\Schema\Map;
use Halogen\Support\Responsive;

/** What a record's View page shows in place of its form. */
final class Infolist
{
    /** @var Map<int>|null */
    private ?Map $columns = null;

    /** @param list<Entry> $entries */
    private function __construct(public readonly array $entries) {}

    /** @param list<Entry> $entries */
    public static function make(array $entries): self
    {
        return new self($entries);
    }

    /** @param array<string, int> $columns How many columns by the container's size, as in `['default' => 1, 'md' => 2, 'xl' => 3]`. */
    public function columns(array $columns): self
    {
        $this->columns = Responsive::counts($columns);

        return $this;
    }

    /**
     * @internal
     *
     * @param  list<Entry>  $entries  Those that the user sees.
     */
    public function toSchema(array $entries): Schema
    {
        return new Schema(
            columns: $this->columns ?? new Map(['default' => 1, 'md' => 2]),
            components: array_map(fn (Entry $entry) => $entry->toSchema(), $entries),
        );
    }
}
