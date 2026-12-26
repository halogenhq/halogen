<?php

declare(strict_types=1);

namespace Halogen\Records;

use Halogen\Http\ListTable;
use Halogen\Schema\RecordGroup;
use Halogen\Schema\TableSummaries;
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
     * @param  list<RecordGroup>|null  $groups  Those of the rows, where the program grouped them.
     * @param  TableSummaries|null  $summaries  Where the program asked for them.
     * @param  array{int|null, bool}  $count  How many records match, where the program asked, and whether more do than it counts.
     */
    public function __construct(public Exposed $at, public ListTable $table, public array $pagination, public array $rows, public ?array $groups = null, public ?TableSummaries $summaries = null, public array $count = [null, false]) {}
}
