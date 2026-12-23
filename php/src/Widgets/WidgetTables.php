<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Halogen\Action\BoundActions;
use Halogen\Eloquent\Conditions;
use Halogen\Http\ActionStates;
use Halogen\Http\ListQuery;
use Halogen\Http\ListTables;
use Halogen\Http\RecordList;
use Halogen\Http\RecordValues;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Http\ResourceSchema;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use LogicException;

/**
 * The records of a table widget.
 *
 * @internal
 */
final readonly class WidgetTables
{
    public function __construct(
        private ResourceAccess $access,
        private ResourceActions $actions,
        private ActionStates $states,
        private RecordValues $values,
        private ResourceSchema $schema,
        private ListTables $tables,
    ) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  WidgetTable<Model>  $shown
     * @param  string  $namespace  What the query string keeps the table's state under.
     * @return array<string, mixed>
     */
    public function of(Resource $resource, WidgetTable $shown, string $namespace, Request $request): array
    {
        $this->access->authorize($resource, 'viewAny');
        $table = $this->tables->of($resource, $shown->sort);
        $size = $shown->opens['per_page'] ?? null;

        if (is_string($size) && ! in_array((int) $size, $table->declared->pageSizes(), true)) {
            throw new LogicException("A widget shows {$size} records of {$resource->slug()} on a page, which its table doesn't offer. Add the size with `paginated()`, or give `limit()`.");
        }

        $table = $shown->columns === null ? $table : $table->only($shown->columns);
        $asked = ListQuery::read($request, $table, $namespace, $shown->opens);
        $rows = $shown->hasRecordActions ? $this->actions->ofRows($resource) : BoundActions::none();
        $list = new RecordList(
            $resource,
            $table,
            $shown->isPaginated ? $asked : $asked->first(),
            $this->access,
            $this->values,
            $this->states,
            $rows,
            BoundActions::none(),
            $shown->narrow === null ? null : Conditions::narrowed($resource->scopedQuery(), $shown->narrow),
            $namespace,
            $shown->isPaginated ? null : $shown->limit,
        );
        $icons = $list->iconNodes();

        return [
            'resource' => $this->schema->inWidget($resource, $table, $rows),
            'records' => $list->records(),
            ...(($groups = $list->groups()) === null ? [] : ['groups' => $groups]),
            ...(($summaries = $list->tableSummaries()) === null ? [] : ['summaries' => $summaries]),
            'query' => $list->query(),
            'can' => $list->can(),
            'recordActions' => $list->actions(),
            'paginated' => $shown->isPaginated,
            ...($icons->entries === [] ? [] : ['recordIconNodes' => $icons]),
        ];
    }
}
