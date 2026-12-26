<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Closure;
use Halogen\Ai\ProgramOperation;
use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\ApprovalAnswer;
use Halogen\Schema\MessageChunk;
use Halogen\Screens\ScreenTool;
use Illuminate\Cache\RateLimiter;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Cache\LockTimeoutException;
use Illuminate\Http\Exceptions\HttpResponseException;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Date;
use Symfony\Component\HttpFoundation\StreamedResponse;

/**
 * Takes a message or the answers to the proposals of one, and runs the assistant's answer.
 *
 * @internal
 */
final readonly class Answering
{
    // When to ask again for a slot, which comes free as an answer ends.
    private const int BUSY_SECONDS = 10;

    // Long past one count, for the lock of a worker that died.
    private const int COUNT_SECONDS = 5;

    public function __construct(
        private Toolboxes $toolboxes,
        private PanelDefinition $panel,
        private PanelResources $resources,
        private AssistantAccess $access,
        private Conversations $conversations,
        private TokenBudget $budget,
        private RateLimiter $limiter,
        private AnswerSlots $slots,
    ) {}

    /** @param list<SharedItem> $shared */
    public function ask(?Conversation $conversation, Authenticatable $user, string $text, array $shared): StreamedResponse
    {
        $this->limit($user);
        $shared = $this->opened($shared);

        return $this->slots->hold($user, 'runs', function () use ($conversation, $user, $text, $shared): StreamedResponse {
            $calls = $this->calls($user, $conversation, $shared);
            [$question, $answer] = $this->conversations->ask($conversation, $user, $text, self::prompt($text, $shared), $shared, array_map($calls->label(...), $shared));

            return $this->run($user, $question, $answer, $shared);
        }) ?? $this->refuseBusy();
    }

    /** @param non-empty-list<ApprovalAnswer> $answers */
    public function approve(Conversation $conversation, Authenticatable $user, array $answers): StreamedResponse
    {
        $answer = $this->conversations->open($conversation);
        abort_unless($answer?->status === AnswerStatus::AwaitingApproval, 409);
        $waiting = array_map(fn (FrozenCall $frozen): string => $frozen->id, Steps::read($answer->steps)->waiting());
        $named = array_map(fn (ApprovalAnswer $answer): string => $answer->id, $answers);
        abort_if(array_diff($named, $waiting) !== [], 404);
        if (count($named) !== count($waiting) || array_diff($waiting, $named) !== []) {
            MessageBody::unanswered();
        }

        return $this->slots->hold($user, 'runs', function () use ($answer, $user, $answers): StreamedResponse {
            $this->conversations->resume($answer);
            $question = $this->conversations->questionOf($answer);
            $shared = $this->opened(array_map(fn (array $sent): SharedItem => new SharedItem($sent), Steps::read($question->steps)->shared));

            return $this->run($user, $question, $answer, $shared, $answers);
        }) ?? $this->refuseBusy();
    }

    /** The answer that another request runs, or null when none does. */
    public function follow(Conversation $conversation, Authenticatable $user): ?StreamedResponse
    {
        $answer = $this->conversations->open($conversation);

        return $answer === null || Conversations::statusOf($answer) !== AnswerStatus::Running
            ? null
            : $this->slots->hold($user, 'followers', fn (): StreamedResponse => MessageStream::follow($answer)) ?? $this->refuseBusy();
    }

    /**
     * @param  list<SharedItem>  $shared
     * @param  list<ApprovalAnswer>  $answers
     */
    private function run(Authenticatable $user, ConversationMessage $question, ConversationMessage $answer, array $shared, array $answers = []): StreamedResponse
    {
        $settings = $this->panel->assistant ?? abort(404);
        $model = $this->access->model($user) ?? abort(404);
        $calls = $this->calls($user, $answer->conversation_id, $shared);

        return MessageStream::of(
            /** @param Closure(list<MessageChunk>): void $send */
            fn (Closure $send) => (new Run($settings, $model, $calls, $this->budget, $this->conversations, $answer, $question, $this->conversations->before($answer), $send))->start($answers),
        );
    }

    /**
     * What of `$shared` the assistant may read, which is all that it hears of: a page, a selection or a form of a resource
     * that isn't open to AI shares nothing.
     *
     * @param  list<SharedItem>  $shared
     * @return list<SharedItem>
     */
    private function opened(array $shared): array
    {
        return array_values(array_filter($shared, function (SharedItem $one): bool {
            if ($one->type === 'screen') {
                return true;
            }
            $access = array_find($this->resources->all(), fn (Resource $resource): bool => in_array($one->resource(), [$resource->slug(), $resource->declaredPath()], true))?->resolveAi();
            $write = $one->key() === null ? ProgramOperation::Create : ProgramOperation::Update;

            return $access !== null && ($access->opens(ProgramOperation::View) || $one->type === 'form' && $access->opens($write));
        }));
    }

    /** @param list<SharedItem> $shared */
    private function calls(Authenticatable $user, Conversation|string|null $conversation, array $shared): Calls
    {
        $id = (string) ($conversation instanceof Conversation ? $conversation->id : $conversation);
        $toolbox = $this->toolboxes->of($user);
        $path = trim("{$this->panel->path}/assistant/conversations/{$id}", '/');

        return new Calls($toolbox, $this->panel, $this->resources, new ScreenTool($toolbox->screens(), $this->resources, $id), $path, $shared);
    }

    private function limit(Authenticatable $user): void
    {
        $key = "halogen.{$this->panel->id}.assistant:".json_encode($user->getAuthIdentifier());
        try {
            // The limiter's first counts of a minute reset one another when they come at once.
            $sent = Cache::lock("{$key}:count", self::COUNT_SECONDS)->block(self::COUNT_SECONDS, fn (): int => $this->limiter->increment($key));
        } catch (LockTimeoutException) {
            $this->refuseBusy();
        }
        if ($sent > ($this->panel->assistant->rateLimit ?? 0)) {
            $this->refuse(max(1, $this->limiter->availableIn($key)), 'errors.descriptions.too_many_requests');
        }
        if ($this->budget->isSpent()) {
            $this->refuse($this->budget->secondsLeft(), 'assistant.errors.budget');
        }
    }

    private function refuseBusy(): never
    {
        $this->refuse(self::BUSY_SECONDS, 'errors.descriptions.too_many_requests');
    }

    private function refuse(int $seconds, string $message): never
    {
        throw new HttpResponseException(response()->json(['message' => Catalog::current()->message($message)], 429, ['Retry-After' => $seconds]));
    }

    /**
     * The user's words for the provider, with what goes with them. What they share is named alone: the model reads it through
     * a tool, whose result is data.
     *
     * @param  list<SharedItem>  $shared
     */
    private static function prompt(string $text, array $shared): string
    {
        $about = 'Today is '.Date::now()->toImmutable()->utc()->toDateString().' (UTC). The user\'s locale is '.app()->getLocale().'.';
        if ($shared !== []) {
            $about .= ' The user shares '.implode('; ', array_map(fn (SharedItem $one): string => $one->described(), $shared)).': call '.Calls::SHARED_CONTEXT.' to read it.';
        }

        return "{$text}\n\n<context>\n{$about}\n</context>";
    }
}
