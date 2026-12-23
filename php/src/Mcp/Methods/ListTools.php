<?php

declare(strict_types=1);

namespace Halogen\Mcp\Methods;

use Halogen\Ai\ProgramEntry;
use Halogen\Ai\Tools\Toolbox;
use Illuminate\Http\Request;
use Laravel\Mcp\Server\Contracts\Method;
use Laravel\Mcp\Server\ServerContext;
use Laravel\Mcp\Transport\JsonRpcRequest;
use Laravel\Mcp\Transport\JsonRpcResponse;

/** @internal */
final readonly class ListTools implements Method
{
    public function __construct(private Request $http) {}

    public function handle(JsonRpcRequest $request, ServerContext $context): JsonRpcResponse
    {
        $tools = [];
        foreach (app(Toolbox::class, ['program' => ProgramEntry::of($this->http)])->offered() as [$tool, $slugs, $isDestructive]) {
            $tools[] = [
                'name' => $tool->value,
                'title' => $tool->title(),
                'description' => $tool->description(),
                'inputSchema' => $tool->input($slugs),
                'outputSchema' => $tool->output(),
                'annotations' => [
                    'readOnlyHint' => ! $tool->writes(),
                    ...($tool->writes() ? ['destructiveHint' => $isDestructive] : []),
                    'idempotentHint' => ! $tool->writes() || $tool->isIdempotent(),
                    'openWorldHint' => false,
                ],
            ];
        }

        return JsonRpcResponse::result($request->id, ['tools' => $tools]);
    }
}
