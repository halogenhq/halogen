<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\ListTables;
use Halogen\Http\ListViews;
use Halogen\Http\PageResource;
use Halogen\Http\ResourceAccess;
use Halogen\PanelResources;
use Halogen\SavedViews\SavedView;
use Halogen\Schema\SavedViewLink;
use Illuminate\Http\JsonResponse;

/** @internal */
final readonly class SavedViewLinkController
{
    public function __invoke(ListViews $views, PanelResources $resources, ResourceAccess $access, ListTables $tables): JsonResponse
    {
        $kept = $views->everyList();
        $lists = [];
        foreach ($resources->everything() as $resource) {
            $path = PanelResources::listPath($resource);
            $isAsked = ! $resource instanceof PageResource && $resource->hasPages() && $resource->parentResource() === null && $kept->contains('resource', $path);
            if ($isAsked && $access->shares($resource) && $views->isKept($table = $tables->of($resource))) {
                $lists[$path] = [$resource->lens()?->shownLabel() ?? $resource->navigationLabel(), $resources->url($resource, 'index'), $table];
            }
        }
        $links = $kept->filter(fn (SavedView $view): bool => isset($lists[$view->resource]))->map(function (SavedView $view) use ($views, $lists): SavedViewLink {
            [$label, $url, $table] = $lists[$view->resource];

            return new SavedViewLink($view->id, $views->isOwn($view), $label, $url, $view->name, $views->stateOf($view, $table));
        });

        return response()->json($links->values())->header('Cache-Control', 'no-store');
    }
}
