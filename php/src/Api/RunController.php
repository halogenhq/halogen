<?php

declare(strict_types=1);

namespace Halogen\Api;

use Halogen\Ai\ProgramEntry;
use Halogen\Ai\Server;
use Halogen\Records\StartedRuns;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

/** @internal */
final readonly class RunController
{
    public function __construct(private StartedRuns $runs) {}

    public function __invoke(Request $request, string $run): JsonResponse
    {
        return new JsonResponse($this->runs->status(ProgramEntry::of($request), Server::Api, $run), headers: ['Cache-Control' => 'no-store']);
    }
}
