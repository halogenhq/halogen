<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Assistant\AssistantAccess;
use Halogen\Assistant\Conversations;
use Halogen\Assistant\MessageBody;
use Halogen\Schema\Conversation;
use Halogen\Schema\ConversationMessages;
use Halogen\Schema\ConversationPage;
use Halogen\Schema\ToolCallRecord;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Http\Response;
use Illuminate\Support\Facades\Auth;

/**
 * @internal
 */
final readonly class ConversationController
{
    public function __construct(private Conversations $conversations, private AssistantAccess $access) {}

    public function index(Request $request): JsonResponse
    {
        $this->admit($request);
        $cursor = $request->query('cursor');

        return self::json($this->conversations->page(is_string($cursor) ? $cursor : null));
    }

    public function show(Request $request, string $conversation): JsonResponse
    {
        $this->admit($request);

        return self::json($this->conversations->messages($this->conversations->find($conversation)));
    }

    public function update(Request $request, string $conversation): JsonResponse
    {
        $this->admit($request);
        $found = $this->conversations->find($conversation);

        return self::json($this->conversations->rename($found, MessageBody::title($request)));
    }

    public function destroy(Request $request, string $conversation): Response
    {
        $this->admit($request);
        $found = $this->conversations->find($conversation);
        $this->conversations->delete($found);

        return response()->noContent();
    }

    /** What the provider received of one call. */
    public function call(Request $request, string $conversation, string $call): JsonResponse
    {
        $this->admit($request);

        return self::json($this->conversations->call($this->conversations->find($conversation), $call));
    }

    private function admit(Request $request): void
    {
        $user = Auth::user();
        abort_unless($user !== null && $this->access->admits($request, $user), 404);
    }

    private static function json(Conversation|ConversationMessages|ConversationPage|ToolCallRecord $value): JsonResponse
    {
        return response()->json($value, headers: ['Cache-Control' => 'private, no-store'], options: JSON_PRESERVE_ZERO_FRACTION);
    }
}
