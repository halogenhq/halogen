<?php

declare(strict_types=1);

namespace Halogen\Mcp\Methods;

use Halogen\Mcp\ClientCapabilities;
use Halogen\Mcp\ScreenDocument;
use Halogen\PanelDefinition;
use Illuminate\Http\Request;
use Laravel\Mcp\Server\Contracts\Method;
use Laravel\Mcp\Server\ServerContext;
use Laravel\Mcp\Transport\JsonRpcRequest;
use Laravel\Mcp\Transport\JsonRpcResponse;

/** @internal */
final readonly class ListResources implements Method
{
    public function __construct(private Request $http, private PanelDefinition $panel) {}

    public function handle(JsonRpcRequest $request, ServerContext $context): JsonRpcResponse
    {
        $isDrawn = ClientCapabilities::of($request)->drawsScreens($this->http) && ScreenDocument::isServed($this->panel);

        return JsonRpcResponse::result($request->id, ['resources' => $isDrawn ? [[
            'uri' => ScreenDocument::current($this->panel)->uri(),
            'name' => 'screen',
            'title' => 'Screen',
            'description' => 'Draws the card that show-screen answers.',
            'mimeType' => ScreenDocument::TYPE,
        ]] : []]);
    }
}
