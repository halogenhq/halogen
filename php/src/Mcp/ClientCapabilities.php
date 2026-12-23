<?php

declare(strict_types=1);

namespace Halogen\Mcp;

use Halogen\Ai\Tools\Proposal;
use Halogen\Ai\Tools\ToolError;
use Halogen\Http\Catalog;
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
        $declared = $request->meta()[MetaKey::CLIENT_CAPABILITIES->value] ?? [];

        return new self($request->isLegacy(), is_array($declared) ? $declared : []);
    }

    public function followsTasks(): bool
    {
        return ! $this->isLegacy && isset($this->declared['extensions']) && is_array($this->declared['extensions']) && isset($this->declared['extensions'][McpServer::TASKS]);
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
