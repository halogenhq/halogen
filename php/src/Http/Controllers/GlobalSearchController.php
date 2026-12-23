<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\GlobalSearch\Palette;
use Halogen\Http\ListQuery;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;

/** @internal */
final readonly class GlobalSearchController
{
    public const int PER_MINUTE = 60;

    public function __invoke(Request $request, Palette $palette): JsonResponse
    {
        $user = Auth::user() ?? throw new AuthorizationException;

        return response()->json($palette->find(ListQuery::text($request->query('search')) ?? '', $user))->header('Cache-Control', 'no-store');
    }
}
