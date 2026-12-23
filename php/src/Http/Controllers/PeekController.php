<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\RecordEntries;
use Halogen\Http\RecordQuery;
use Halogen\Http\ResourceAccess;
use Halogen\PanelResources;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

/** @internal */
final readonly class PeekController
{
    public function __construct(
        private PanelResources $resources,
        private ResourceAccess $access,
        private RecordEntries $entries,
        #[RouteParameter('resource')] private string $resource,
    ) {}

    public function __invoke(Request $request, string $record): JsonResponse
    {
        $of = $this->resources->get($this->resource);
        abort_unless($of->hasViewPage(), 404);
        $infolist = $of->resolveInfolist() ?? abort(404);
        $found = RecordQuery::ofRoute($of, $record)->firstOrFail();
        $this->access->authorize($of, 'view', $found);
        $chosen = $request->query->all()['entries'] ?? [];
        // A name that the infolist lacks, or that the user doesn't see, shows nothing.
        $chosen = is_array($chosen) ? array_values(array_filter($chosen, is_string(...))) : [];

        return response()->json($this->entries->peek($of, $infolist, $found, $chosen))->header('Cache-Control', 'no-store');
    }
}
