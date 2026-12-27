<?php

declare(strict_types=1);

namespace Halogen\Mcp\Methods;

use Generator;
use Halogen\Mcp\ClientCapabilities;
use Halogen\Mcp\ScreenDocument;
use Halogen\PanelDefinition;
use Illuminate\Http\Request;
use Laravel\Mcp\Server\Contracts\Method;
use Laravel\Mcp\Server\Methods\ReadResource as OfTheServer;
use Laravel\Mcp\Server\ServerContext;
use Laravel\Mcp\Transport\JsonRpcRequest;
use Laravel\Mcp\Transport\JsonRpcResponse;

/** @internal */
final readonly class ReadResource implements Method
{
    public function __construct(private Request $http, private PanelDefinition $panel, private OfTheServer $others) {}

    /** @return Generator<JsonRpcResponse>|JsonRpcResponse */
    public function handle(JsonRpcRequest $request, ServerContext $context): Generator|JsonRpcResponse
    {
        $uri = $request->get('uri');
        $document = is_string($uri) && ClientCapabilities::of($request)->drawsScreens($this->http) ? ScreenDocument::at($this->panel, $uri) : null;

        return $document === null ? $this->others->handle($request, $context) : JsonRpcResponse::result($request->id, ['contents' => [[
            'uri' => $uri,
            'mimeType' => ScreenDocument::TYPE,
            'text' => $document->html(),
            '_meta' => ['ui' => ['prefersBorder' => true]],
        ]]]);
    }
}
