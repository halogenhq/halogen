<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Action\BoundActions;
use Halogen\Http\ActionStates;
use Halogen\Http\FormChoices;
use Halogen\Http\ListQuery;
use Halogen\Http\ListTables;
use Halogen\Http\RecordList;
use Halogen\Http\RecordValues;
use Halogen\Http\RelatedRecords;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceSchema;
use Halogen\PanelResources;
use Halogen\Schema\Absent;
use Halogen\Schema\SelectOption;
use Halogen\Schema\SelectTable;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

/**
 * The related resource's table, where a select chooses one of the records that it offers.
 *
 * @internal
 */
final readonly class SelectTableController
{
    public function __construct(
        private PanelResources $resources,
        private ResourceAccess $access,
        private FormChoices $choices,
        private RelatedRecords $related,
        private RecordValues $values,
        private ActionStates $states,
        private ResourceSchema $schema,
        private ListTables $tables,
    ) {}

    public function __invoke(Request $request, #[RouteParameter('resource')] string $resource, string $field): JsonResponse
    {
        [$offered, $related] = $this->choices->opened($this->resources->get($resource), $field, 'tableSelect', ListQuery::text($request->query('parent')));
        $table = $this->tables->of($related)->numbered();
        $records = $this->related->offered($offered, ListQuery::text($request->query('record')));
        $list = new RecordList($related, $table, ListQuery::read($request, $table), $this->access, $this->values, $this->states, BoundActions::none(), BoundActions::none(), $records);

        return response()->json(new SelectTable(
            options: array_map(fn (Model $record): SelectOption => $this->related->option($offered, $record), $list->models()),
            query: $list->query(),
            records: $list->page(),
            resource: $this->schema->choosing($related, $table),
            recordIconNodes: ($icons = $list->iconNodes())->entries === [] ? Absent::Property : $icons,
        ));
    }
}
