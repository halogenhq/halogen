<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Assistant\AssistantAccess;
use Halogen\Assistant\Conversations;
use Halogen\Assistant\Toolboxes;
use Halogen\PanelResources;
use Halogen\Schema\PageComponent;
use Halogen\Schema\ScreenSource;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Inertia\Inertia;
use Inertia\Response;

/**
 * A screen that a call of the user's own conversation showed, which nobody saved.
 *
 * @internal
 */
final readonly class CalledScreenController
{
    public function __construct(private Conversations $conversations, private Toolboxes $toolboxes, private AssistantAccess $access) {}

    public function show(Request $request, string $conversation, string $call, PanelResources $resources): Response
    {
        $screen = $this->screen($request, $conversation, $call);
        $url = $resources->route('assistant.calls.screen', ['conversation' => $conversation, 'call' => $call]);

        return Inertia::render(PageComponent::ScreensShow->value, [
            'view' => $this->toolboxes->of(Auth::user())->screens()->read($screen)->view($url, fn (int $part): string => "{$url}/{$part}"),
            'source' => new ScreenSource($conversation, $call),
        ]);
    }

    public function part(Request $request, string $conversation, string $call, string $part): JsonResponse
    {
        return $this->toolboxes->of(Auth::user())->screens()->answer($this->screen($request, $conversation, $call), (int) $part, $request);
    }

    /** @return array<string, mixed> */
    private function screen(Request $request, string $conversation, string $call): array
    {
        $user = Auth::user();
        abort_unless($user !== null && $this->access->admits($request, $user), 404);

        return $this->conversations->screen($this->conversations->find($conversation), $call);
    }
}
