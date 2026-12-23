<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Closure;
use Halogen\Ai\Grant;
use Halogen\Ai\Program;
use Halogen\Ai\Tools\Toolbox;
use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Schema\AiScope;
use Halogen\Schema\ApprovalAnswer;
use Halogen\Schema\MessageChunk;
use Illuminate\Cache\RateLimiter;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model as EloquentModel;
use Illuminate\Http\Exceptions\HttpResponseException;
use Illuminate\Support\Facades\Date;
use Symfony\Component\HttpFoundation\StreamedResponse;

/**
 * Takes a message or the answers to the proposals of one, and runs the assistant's answer.
 *
 * @internal
 */
final readonly class Answering
{
    public function __construct(
        private Container $container,
        private PanelDefinition $panel,
        private PanelResources $resources,
        private AssistantAccess $access,
        private Conversations $conversations,
        private TokenBudget $budget,
        private RateLimiter $limiter,
    ) {}

    /** @param list<SharedItem> $shared */
    public function ask(?Conversation $conversation, Authenticatable $user, string $text, array $shared): StreamedResponse
    {
        $this->limit($user);
        $calls = $this->calls($user, $conversation, $shared);
        [$question, $answer] = $this->conversations->ask($conversation, $user, $text, self::prompt($text, $shared), $shared, array_map($calls->label(...), $shared));

        return $this->run($user, $question, $answer, $shared);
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
        $this->conversations->resume($answer);
        $question = $this->conversations->questionOf($answer);
        $shared = array_map(fn (array $sent): SharedItem => new SharedItem($sent), Steps::read($question->steps)->shared);

        return $this->run($user, $question, $answer, $shared, $answers);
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

    /** @param list<SharedItem> $shared */
    private function calls(Authenticatable $user, Conversation|string|null $conversation, array $shared): Calls
    {
        abort_unless($user instanceof EloquentModel, 404);
        $id = $conversation instanceof Conversation ? $conversation->id : $conversation;
        $key = $user->getAuthIdentifier();
        $program = new Program($user, Grant::make(...AiScope::cases()), 'assistant:'.(is_scalar($key) ? $key : ''), '', '');
        $path = trim("{$this->panel->path}/assistant/conversations/{$id}", '/');

        return new Calls(new Toolbox($this->container, $program, $this->panel->assistant->actions ?? []), $this->panel, $this->resources, $path, $shared);
    }

    private function limit(Authenticatable $user): void
    {
        $key = "halogen.{$this->panel->id}.assistant:".json_encode($user->getAuthIdentifier());
        if (! $this->limiter->attempt($key, $this->panel->assistant->rateLimit ?? 0, fn (): bool => true)) {
            $this->refuse($this->limiter->availableIn($key), 'errors.descriptions.too_many_requests');
        }
        if ($this->budget->isSpent()) {
            $this->refuse($this->budget->secondsLeft(), 'assistant.errors.budget');
        }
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
