<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\IdleLogin;
use Halogen\Schema\Absent;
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
        [$idle, $login] = [$this->idle->secondsLeft($request), $this->idle->loginSecondsLeft($request)];
        abort_if($idle === null && $login === null, 404);

        return new JsonResponse(new IdleStatus($login ?? Absent::Property, $idle ?? Absent::Property), headers: ['Cache-Control' => 'no-store']);
    }

    /** The middleware counted the request. */
    public function store(): Response
    {
        abort_unless($this->idle->isCounted(), 404);

        return response()->noContent();
    }
}
