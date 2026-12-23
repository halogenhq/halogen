<?php

declare(strict_types=1);

namespace Halogen\Api;

use Halogen\Ai\ServerAddress;
use Halogen\PanelDefinition;
use Halogen\Schema\AiScope;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

/**
 * RFC 9728's metadata of the API or the MCP server as a protected resource. It answers any tenant's path alike, which says nothing of which
 * exist.
 *
 * @internal
 */
final readonly class MetadataController
{
    public function __construct(private PanelDefinition $panel) {}

    public function __invoke(Request $request): JsonResponse
    {
        return new JsonResponse([
            'resource' => ServerAddress::called($request, ApiRoutes::root($request)),
            'authorization_servers' => $this->panel->programs->oauth === null ? [] : [$this->panel->serverUrl()],
            'scopes_supported' => array_column(AiScope::cases(), 'value'),
            'bearer_methods_supported' => ['header'],
            'resource_name' => $this->panel->brand().($request->route('server') === 'mcp' ? '' : ' API'),
        ], headers: ['Cache-Control' => 'public, max-age=3600']);
    }
}
