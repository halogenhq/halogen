<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio;

use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

final class MoveEvent
{
    public function __invoke(Request $request): JsonResponse
    {
        /** @var array{day: string} $input */
        $input = $request->validate(['day' => 'required|date']);

        return response()->json(['moved' => $input['day']]);
    }
}
