<?php

declare(strict_types=1);

namespace Halogen\Mcp\Methods;

use Halogen\Ai\ProgramEntry;
use Halogen\Ai\Tools\Seals;
use Halogen\Mcp\Tasks;
use Illuminate\Http\Request;
use Laravel\Mcp\Server\Contracts\Method;
use Laravel\Mcp\Server\ServerContext;
use Laravel\Mcp\Transport\JsonRpcRequest;
use Laravel\Mcp\Transport\JsonRpcResponse;

/** @internal */
final readonly class CancelTask implements Method
{
    public function __construct(private Request $http) {}

    public function handle(JsonRpcRequest $request, ServerContext $context): JsonRpcResponse
    {
        $program = ProgramEntry::of($this->http);

        app(Tasks::class, ['program' => $program, 'seals' => app(Seals::class, ['program' => $program])])->cancel($request);

        return JsonRpcResponse::result($request->id, []);
    }
}
