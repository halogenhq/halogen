<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Eloquent\RelatedColumn;
use Halogen\Form\Field;
use Halogen\Form\Select;
use Halogen\Http\ListQuery;
use Halogen\Http\ListTables;
use Halogen\Http\RelatedRecords;
use Halogen\Http\ResourceAccess;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Table\Filter;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

/**
 * The options of a relationship's select or filter, as the user types.
 *
 * @internal
 */
final readonly class OptionsController
{
    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(
        PanelResources $resources,
        private ResourceAccess $access,
        private RelatedRecords $related,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function field(Request $request, string $field): JsonResponse
    {
        $select = array_find($this->resource->resolveForm()->fields, fn (Field $one): bool => $one->name() === $field);
        abort_unless($select instanceof Select && $select->isRelationship(), 404);
        // A field that the policy decides on each record is on some record's page.
        if (! $this->access->decidesByRecord($this->resource, $select) && ! $this->access->shows($this->resource, $select, null)) {
            throw new AuthorizationException;
        }
        $search = ListQuery::text($request->query('search'));

        return response()->json($request->query->has('page')
            ? $this->related->page($select->title(), $search, ListQuery::whole($request->query('page')) ?? 1)->withQueryString()
            : $this->related->options($select->title(), $search));
    }

    public function filter(Request $request, ListTables $tables, string $filter): JsonResponse
    {
        $this->access->authorize($this->resource, 'viewAny');
        $title = array_find($tables->of($this->resource)->filters, fn (Filter $one): bool => $one->name === $filter)?->column;
        abort_unless($title instanceof RelatedColumn, 404);
        $keys = $request->query('values');

        return response()->json(is_array($keys)
            ? $this->related->chosen($title, array_values(array_filter(array_map(ListQuery::text(...), $keys), is_string(...))))
            : $this->related->options($title, ListQuery::text($request->query('search'))));
    }
}
