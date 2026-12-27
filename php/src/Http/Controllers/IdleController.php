<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\IdleLogin;
use Halogen\Schema\IdleStatus;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Http\Response;

/** @internal */
final readonly class IdleController
{
    public function __construct(private IdleLogin $idle) {}

    public function show(Request $request): JsonResponse
    {
        return new JsonResponse(new IdleStatus($this->idle->secondsLeft($request) ?? abort(404)), headers: ['Cache-Control' => 'no-store']);
    }

    /** The middleware counted the request. */
    public function store(): Response
    {
        abort_unless($this->idle->isCounted(), 404);

        return response()->noContent();
    }
}
