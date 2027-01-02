<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Halogen\Action\BoundActions;
use Halogen\Eloquent\Conditions;
use Halogen\Http\ActionStates;
use Halogen\Http\ListQuery;
use Halogen\Http\ListTable;
use Halogen\Http\ListTables;
use Halogen\Http\RecordList;
use Halogen\Http\RecordValues;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Http\ResourceSchema;
use Halogen\Http\SourceResource;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Map;
use Halogen\Table\Pagination;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use LogicException;

/**
 * The records of a table widget, of a calendar widget or of a planner widget.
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
        private PanelResources $resources,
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

        if (is_string($size)) {
            $most = $table->declared->maxSelectableRecords;
            $table = (int) $size >= 1 && (int) $size <= $most ? $table->offering((int) $size)
                : throw new LogicException("A widget shows {$size} records of {$resource->slug()} on a page, which holds from 1 to {$most}, its table's maxSelectableRecords().");
        }

        $table = $shown->columns === null ? $table : $table->named($shown->columns);
        $table = $shown->isSearchable ? $table : $table->withoutSearch();
        $asked = ListQuery::read($request, $table, $namespace, $shown->opens, $shown->layout);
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

        $hasList = $shown->narrow === null && $resource->hasPages() && $resource->parentResource() === null;

        return [
            ...$this->shown($resource, $shown->layout === null ? $table->asRows() : $table->onLayout($shown->layout), $list, $rows, $shown->isPaginated),
            ...($hasList ? ['listUrl' => $this->resources->url($resource, 'index', isAbsolute: true)] : []),
        ];
    }

    /**
     * A page of the table as rows without actions, whose state the query string keeps by itself.
     *
     * @param  \Halogen\Resource<Model>  $resource  One whose list the user may open.
     * @param  array<string, mixed>  $opens  As the query string has it.
     * @return array<string, mixed>
     */
    public function ofScreen(Resource $resource, ListTable $table, array $opens, Request $request): array
    {
        $none = BoundActions::none();
        $list = new RecordList($resource, $table, ListQuery::read($request, $table, opens: $opens), $this->access, $this->values, $this->states, $none, $none);

        return $this->shown($resource, $table, $list, $none, $table->declared->pagination !== Pagination::None);
    }

    /** @return array<string, mixed> */
    public function ofSource(SourceResource $source, Request $request): array
    {
        $table = $this->tables->of($source)->asRows();
        $none = BoundActions::none();
        $list = new RecordList($source, $table, ListQuery::read($request, $table, 'table'), $this->access, $this->values, $this->states, $none, $none, namespace: 'table');

        return $this->shown($source, $table, $list, $none, $table->declared->pagination !== Pagination::None);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<string, mixed>
     */
    private function shown(Resource $resource, ListTable $table, RecordList $list, BoundActions $rows, bool $isPaginated): array
    {
        $icons = $list->iconNodes();
        $urls = $resource instanceof SourceResource && $table->declared->recordUrl === null ? null : $list->urlsOutsideTheList();

        return [
            'resource' => $this->schema->inWidget($resource, $table, $rows),
            'records' => $list->records(),
            ...(($planned = $list->plannerRows()) === null ? [] : ['plannerRows' => $planned]),
            ...(($summaries = $list->tableSummaries()) === null ? [] : ['summaries' => $summaries]),
            'query' => $list->query(),
            'can' => $resource instanceof SourceResource ? new Map : $list->can(),
            'recordActions' => $resource instanceof SourceResource ? new Map : $list->actions(),
            'paginated' => $isPaginated,
            ...($icons->entries === [] ? [] : ['recordIconNodes' => $icons]),
            ...($urls === null || $urls->entries === [] ? [] : ['recordUrls' => $urls]),
        ];
    }
}
