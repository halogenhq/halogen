<?php

declare(strict_types=1);

namespace Halogen\Screens;

use Halogen\Ai\ProgramOperation;
use Halogen\Ai\Tools\Arguments;
use Halogen\Ai\Tools\Reach;
use Halogen\Ai\Tools\Tool;
use Halogen\Assistant\Fields;
use Halogen\Http\ListQuery;
use Halogen\Http\ListTable;
use Halogen\Records\Exposed;
use Halogen\Records\ProgramGate;
use Halogen\Records\ProgramRecords;
use Throwable;

/**
 * What a part reads of a resource, past the gates of list-records and in its words.
 *
 * @internal
 */
final readonly class ScreenLists
{
    public function __construct(private Reach $reach, private ProgramGate $gate, private ProgramRecords $records) {}

    /**
     * @param  Fields  $part  One that a screen may hold.
     * @return array{Exposed, ListTable, ListQuery}
     *
     * @throws Unreadable
     */
    public function asked(Fields $part, string $path): array
    {
        try {
            $at = $this->reach->target(Arguments::of(Tool::ListRecords, array_intersect_key($part->values, ['resource' => true, 'parent' => true])), ProgramOperation::ViewAny);
            $this->gate->authorize($at, ProgramOperation::ViewAny);
        } catch (Throwable $refused) {
            throw Unreadable::of($refused, "{$path}.resource");
        }
        $filters = $part->map('filters');
        $asked = array_intersect_key($part->values, ['tab' => true, 'lens' => true, 'search' => true, 'sort' => true, 'group' => true]);
        try {
            return $this->records->asked($at, [...$asked, 'per_page' => (string) $part->number('per_page'), ...($filters === [] ? [] : ['filter' => $filters])], $at->resource->path());
        } catch (Throwable $refused) {
            throw Unreadable::of($refused, $path);
        }
    }
}
