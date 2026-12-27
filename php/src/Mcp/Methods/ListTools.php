<?php

declare(strict_types=1);

namespace Halogen\Mcp\Methods;

use Halogen\Ai\ProgramEntry;
use Halogen\Ai\Tools\Toolbox;
use Halogen\Mcp\ClientCapabilities;
use Halogen\Mcp\ScreenDocument;
use Halogen\Mcp\ScreenTool;
use Halogen\PanelDefinition;
use Illuminate\Http\Request;
use Laravel\Mcp\Server\Contracts\Method;
use Laravel\Mcp\Server\ServerContext;
use Laravel\Mcp\Transport\JsonRpcRequest;
use Laravel\Mcp\Transport\JsonRpcResponse;

/** @internal */
final readonly class ListTools implements Method
{
    public function __construct(private Request $http, private PanelDefinition $panel) {}

    public function handle(JsonRpcRequest $request, ServerContext $context): JsonRpcResponse
    {
        $tools = [];
        $program = ProgramEntry::of($this->http);
        foreach (app(Toolbox::class, ['program' => $program])->offered() as [$tool, $slugs, $isDestructive]) {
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
        $screen = ClientCapabilities::of($request)->drawsScreens($this->http) && ScreenDocument::isServed($this->panel) ? new ScreenTool($program, $this->panel)->definition() : null;
        if ($screen !== null) {
            $tools[] = $screen;
        }

        return JsonRpcResponse::result($request->id, ['tools' => $tools]);
    }
}
