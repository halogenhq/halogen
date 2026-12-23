<?php

declare(strict_types=1);

namespace Halogen\Api;

use Halogen\Ai\ProgramEntry;
use Halogen\Ai\ProgramOperation;
use Halogen\GlobalSearch\Palette;
use Halogen\Http\ListQuery;
use Halogen\Http\ResourceAccess;
use Halogen\Records\Exposed;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

/** @internal */
final readonly class SearchController
{
    public function __invoke(Request $request, Palette $palette, ResourceAccess $access): JsonResponse
    {
        $program = ProgramEntry::of($request);
        $searched = array_filter($palette->searched(), function (array $searched) use ($program, $access): bool {
            [$resource] = $searched;
            $at = new Exposed($resource, $resource->resolveApi(), $program);

            // A result shows what the panel's pages do, so a resource that tells programs less has none.
            return $at->access->withheld === [] && $at->representation() === null
                && $at->grants(ProgramOperation::ViewAny) && $access->allows($resource, 'viewAny');
        });

        return new JsonResponse($palette->among(array_values($searched), ListQuery::text($request->query('search')) ?? ''), headers: ['Cache-Control' => 'no-store']);
    }
}
