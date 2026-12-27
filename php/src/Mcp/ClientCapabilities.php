<?php

declare(strict_types=1);

namespace Halogen\Mcp;

use Halogen\Ai\Tools\Proposal;
use Halogen\Ai\Tools\ToolError;
use Halogen\Http\Catalog;
use Halogen\Mcp\Middleware\KeepScreens;
use Illuminate\Http\Request;
use Laravel\Mcp\Enums\MetaKey;
use Laravel\Mcp\Transport\JsonRpcRequest;

/**
 * What the client of a request can do for its user.
 *
 * @internal
 */
final readonly class ClientCapabilities
{
    /** @param array<mixed> $declared */
    private function __construct(private bool $isLegacy, private array $declared) {}

    public static function of(JsonRpcRequest $request): self
    {
        $declared = $request->method === 'initialize' ? $request->get('capabilities') : $request->meta()[MetaKey::CLIENT_CAPABILITIES->value] ?? [];

        return new self($request->isLegacy(), is_array($declared) ? $declared : []);
    }

    public function followsTasks(): bool
    {
        return ! $this->isLegacy && $this->extension(McpServer::TASKS) !== null;
    }

    /** Whether the client draws an HTML document of the server's in its chat. */
    public function drawsScreens(Request $http): bool
    {
        if ($this->isLegacy && KeepScreens::kept($http)) {
            return true;
        }
        $types = $this->extension(McpServer::UI)['mimeTypes'] ?? null;

        return is_array($types) && in_array(ScreenDocument::TYPE, $types, true);
    }

    /** @return array<mixed>|null What the client declares of the extension, or null where it doesn't. */
    private function extension(string $name): ?array
    {
        $extensions = $this->declared['extensions'] ?? null;

        return is_array($extensions) && isset($extensions[$name]) ? (array) $extensions[$name] : null;
    }

    /**
     * The question as the client asks it: in a form, or on the panel's own page where it takes none.
     *
     * @return array<string, mixed>
     *
     * @throws ToolError
     */
    public function question(Proposal $proposal): array
    {
        $elicitation = $this->declared['elicitation'] ?? null;
        $refused = fn (string $why): ToolError => new ToolError('confirmation_unavailable', "This call needs the user's confirmation, {$why}");
        if ($this->isLegacy) {
            throw $refused('which a client asks for from MCP 2026-07-28 on: ask the user to run it in the admin panel, or to update the client.');
        }
        if (! is_array($elicitation)) {
            throw $refused('and this client declares no elicitation to ask for it: ask the user to run it in the admin panel.');
        }
        // One that names neither takes forms.
        if (isset($elicitation['form']) || ! isset($elicitation['url'])) {
            return [
                'mode' => 'form',
                'message' => $proposal->message,
                'requestedSchema' => [
                    'type' => 'object',
                    'properties' => [Confirmation::FIELD => ['type' => 'boolean', 'title' => Catalog::current()->message('mcp.confirmation.field')]],
                    'required' => [Confirmation::FIELD],
                ],
            ];
        }

        return $proposal->page === null
            ? throw $refused('which the admin panel has no page to ask for and this client takes no form for: ask the user to run it in the panel.')
            : ['mode' => 'url', 'message' => Catalog::current()->message('mcp.confirmation.in_panel', ['message' => $proposal->message]), 'url' => $proposal->page];
    }
}
