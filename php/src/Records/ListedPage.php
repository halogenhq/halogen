<?php

declare(strict_types=1);

namespace Halogen\Records;

use Halogen\Http\ListTable;
use Illuminate\Database\Eloquent\Model;

/**
 * A page of a list as a program reads it.
 *
 * @internal
 */
final readonly class ListedPage
{
    /**
     * @param  Exposed  $at  The resource through the lens that the program asked for.
     * @param  array<string, mixed>  $pagination
     * @param  list<array{Model, array<string, mixed>}>  $rows  Each record with what the program reads of it.
     */
    public function __construct(public Exposed $at, public ListTable $table, public array $pagination, public array $rows) {}
}
