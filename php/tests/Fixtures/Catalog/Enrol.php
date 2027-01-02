<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Catalog;

use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

final class Enrol
{
    public function __invoke(Request $request, string $course): JsonResponse
    {
        return response()->json(['enrolled' => $course]);
    }
}
