<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Assistant\Answering;
use Halogen\Assistant\AssistantAccess;
use Halogen\Assistant\Conversations;
use Halogen\Assistant\MessageBody;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Http\Request;
use Illuminate\Http\Response;
use Illuminate\Support\Facades\Auth;
use Symfony\Component\HttpFoundation\StreamedResponse;

/**
 * @internal
 */
final readonly class AnswerController
{
    public function __construct(private Answering $answering, private Conversations $conversations, private AssistantAccess $access) {}

    public function store(Request $request, ?string $conversation = null): StreamedResponse
    {
        $user = $this->user($request);
        $found = $conversation === null ? null : $this->conversations->find($conversation);
        [$text, $shared] = MessageBody::message($request);

        return $this->answering->ask($found, $user, $text, $shared);
    }

    public function approve(Request $request, string $conversation): StreamedResponse
    {
        $user = $this->user($request);
        $found = $this->conversations->find($conversation);

        return $this->answering->approve($found, $user, MessageBody::answers($request));
    }

    /** The run that goes on, for a page that didn't start it. */
    public function show(Request $request, string $conversation): StreamedResponse|Response
    {
        $user = $this->user($request);

        return $this->answering->follow($this->conversations->find($conversation), $user) ?? response()->noContent();
    }

    public function destroy(Request $request, string $conversation): Response
    {
        $this->user($request);
        $this->conversations->stop($this->conversations->find($conversation));

        return response()->noContent();
    }

    private function user(Request $request): Authenticatable
    {
        $user = Auth::user();
        abort_unless($user !== null && $this->access->admits($request, $user), 404);

        return $user;
    }
}
