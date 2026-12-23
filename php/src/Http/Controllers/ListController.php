<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\RecordEntries;
use Halogen\Http\RecordQuery;
use Halogen\Http\ResourceAccess;
use Halogen\PanelResources;
use Halogen\Resource;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;

/**
 * What a list asks for of its rows once it shows them.
 *
 * @internal
 */
final readonly class ListController
{
    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(
        PanelResources $resources,
        private ResourceAccess $access,
        private RecordEntries $entries,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
        $this->access->authorize($this->resource, 'viewAny');
    }

    /** What an opened row shows of its record. */
    public function expansion(string $record): JsonResponse
    {
        $expansion = $this->resource->resolveTable()->expansion ?? abort(404);
        $found = RecordQuery::ofRoute($this->resource, $record)->firstOrFail();

        return response()->json($this->entries->content($this->resource, $expansion, $found))->header('Cache-Control', 'no-store');
    }
}
