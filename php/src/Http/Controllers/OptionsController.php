<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Eloquent\RelatedColumn;
use Halogen\Http\FieldOptions;
use Halogen\Http\ListQuery;
use Halogen\Http\ListTables;
use Halogen\Http\RelatedRecords;
use Halogen\Http\ResourceAccess;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Table\Filter;
use Halogen\Table\SelectFilter;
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

    public function field(Request $request, FieldOptions $options, string $field): JsonResponse
    {
        $select = FieldOptions::select($this->resource->resolveForm()->fields, $field);
        // A field that the policy decides on each record is on some record's page.
        if (! $this->access->decidesByRecord($this->resource, $select) && ! $this->access->shows($this->resource, $select, null)) {
            throw new AuthorizationException;
        }

        return $options->answer($request, $select);
    }

    public function filter(Request $request, ListTables $tables, string $filter): JsonResponse
    {
        $this->access->authorize($this->resource, 'viewAny');
        $found = array_find($tables->of($this->resource)->filters, fn (Filter $one): bool => $one->name === $filter);
        abort_unless($found instanceof SelectFilter, 404);
        $search = ListQuery::text($request->query('search'));
        $keys = $request->query('values');
        $keys = is_array($keys) ? array_values(array_filter(array_map(ListQuery::text(...), $keys), is_string(...))) : null;
        $title = $found->column;
        if (! $title instanceof RelatedColumn) {
            $options = $keys === null ? $found->found($search ?? '') : $found->labelled(array_slice($keys, 0, RelatedRecords::LIMIT));
            abort_if($options === null || ! $found->findsOptions(), 404);

            return response()->json($options);
        }

        return response()->json($keys === null ? $this->related->options($title, $search) : $this->related->chosen($title, $keys));
    }
}
