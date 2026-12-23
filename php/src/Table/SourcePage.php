<?php

declare(strict_types=1);

namespace Halogen\Table;

use Illuminate\Database\Eloquent\Model;

/**
 * @template TRow of Model
 */
final readonly class SourcePage
{
    /**
     * @param  iterable<TRow>  $rows
     * @param  int|null  $total  How many rows the query matches, or null where the source can't tell.
     */
    public function __construct(public iterable $rows, public ?int $total = null) {}
}
