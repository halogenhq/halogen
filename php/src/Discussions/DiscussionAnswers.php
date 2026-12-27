<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Closure;
use Halogen\Assistant\AssistantAccess;
use Halogen\Assistant\Model\Model as AiModel;
use Halogen\Assistant\TokenBudget;
use Halogen\Events\DiscussionChanged;
use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Halogen\Schema\DiscussionAnswerRead;
use Halogen\Schema\DiscussionAnswerStatus;
use Halogen\Transfers\Origin;
use Halogen\Transfers\PanelSession;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Container\Container;
use Illuminate\Support\Facades\Date;
use Laravel\Ai\Messages\UserMessage;
use Laravel\Ai\Responses\Data\FinishReason;
use RuntimeException;
use Throwable;

/**
 * Answers a question in a discussion, for as long as its asker may still ask. The model gets no tool.
 *
 * @internal
 */
final readonly class DiscussionAnswers
{
    private const int TOKENS = 1_500;

    public function __construct(private PanelSession $session, private Container $container, private Messages $messages) {}

    public function answer(AssistantQuestion $question): void
    {
        try {
            $answered = $this->asAsker($question, fn (DiscussionContext $context, Authenticatable $asker, AiModel $model): ?array => $this->ask($question, $context, $asker, $model));
            if ($answered !== null) {
                // The asker may have lost their access while the model wrote.
                $this->asAsker($question, fn (DiscussionContext $context, Authenticatable $asker) => $this->save($question, $asker, ...$answered));
            }
        } catch (AuthorizationException) {
            $this->fail($question);
        } catch (Throwable $failure) {
            report($failure);
            $this->fail($question);
        }
    }

    public function fail(AssistantQuestion $question): void
    {
        if ($this->messages->failAnswer($question->answer)) {
            self::announce($question);
        }
    }

    /**
     * @template TResult
     *
     * @param  Closure(DiscussionContext, Authenticatable, AiModel): TResult  $run
     * @return TResult
     *
     * @throws AuthorizationException
     */
    private function asAsker(AssistantQuestion $question, Closure $run): mixed
    {
        $at = new Origin($question->panel, $question->user, $question->resource, $question->tenant, null, null, null, null, $question->locale, $question->timezone);

        return $this->session->resume($at, function (mixed $resource, Authenticatable $asker) use ($question, $run): mixed {
            $context = $this->container->make(DiscussionAccess::class)->at($question->type, $question->key);
            $model = $this->container->make(AssistantAccess::class)->modelOfJob($asker);

            return $context !== null && $context->canPost && $context->reads !== null && $model !== null ? $run($context, $asker, $model) : throw new AuthorizationException;
        });
    }

    /** @return array{string, DiscussionAnswerRead}|null Null where nobody waits for the answer any more. */
    private function ask(AssistantQuestion $question, DiscussionContext $context, Authenticatable $asker, AiModel $model): ?array
    {
        $users = $this->container->make(DiscussionUsers::class);
        $answer = $this->messages->find($users, $context, $question->answer);
        if ($answer?->answer !== DiscussionAnswerStatus::Running) {
            return null;
        }
        $asked = $this->messages->find($users, $context, (string) $answer->answers);
        if ($asked === null || $asked->isDeleted) {
            $this->messages->forget($answer->id);
            self::announce($question);

            return null;
        }
        $budget = $this->container->make(TokenBudget::class);
        if ($budget->isSpent()) {
            throw new AuthorizationException;
        }
        $instructions = DiscussionPrompt::instructions($this->container->make(PanelDefinition::class)->assistant?->instructions);
        [$text, $read] = $this->prompt($question, $context, $asker, $answer, $asked);
        $step = new AnswerStep(strlen($instructions) + strlen($text));
        try {
            $said = $model->step($instructions, [new UserMessage($text)], [], $step, self::TOKENS);
        } catch (Throwable $cut) {
            $budget->spend(array_sum($step->tokens->ofCut()));
            throw $cut;
        }
        $budget->spend(array_sum($step->tokens->ofWhole()));
        $words = trim($said->text);

        return [match (true) {
            $words === '' => throw new RuntimeException('The AI provider answered a discussion with no words.'),
            $said->reason === FinishReason::Length => "{$words}…",
            default => $words,
        }, $read];
    }

    /** @return array{string, DiscussionAnswerRead} */
    private function prompt(AssistantQuestion $question, DiscussionContext $context, Authenticatable $asker, StoredMessage $answer, StoredMessage $asked): array
    {
        [$threads, $users] = [$this->container->make(DiscussionThreads::class), $this->container->make(DiscussionUsers::class)];
        [$resource, $record] = $this->container->make(DiscussionAccess::class)->recordAt($question->type, $question->key) ?? throw new AuthorizationException;
        $author = fn (StoredMessage $message): ?string => match (true) {
            $message->answer !== null => 'Assistant',
            $message->author !== null => $threads->user($message->author)->name,
            default => null,
        };
        $messages = array_map(fn (StoredMessage $message): array => [$author($message), $message->body], $this->messages->before($users, $context, $answer, DiscussionPrompt::MESSAGES + 1));
        $fields = $this->container->make(DiscussionFields::class)->of($resource, $record);
        $text = DiscussionPrompt::text(
            $asked->body,
            $threads->user($asker)->name,
            $question->locale,
            Date::now()->toImmutable()->utc()->toDateString(),
            $messages,
            $fields,
        );

        // With the question.
        return [$text, new DiscussionAnswerRead(array_column($fields, 0), DiscussionPrompt::readOf(array_column($messages, 1)) + 1)];
    }

    private function save(AssistantQuestion $question, Authenticatable $asker, string $text, DiscussionAnswerRead $read): void
    {
        if (! $this->messages->completeAnswer($question->answer, $text, $read)) {
            return;
        }
        self::announce($question);
        DeliverMessage::dispatch(new Delivery(
            $question->panel,
            $question->resource,
            $question->type,
            $question->key,
            $question->tenant,
            DiscussionReason::Reply,
            Catalog::current()->message('assistant.title'),
            MessageBody::excerpt($text),
            DiscussionUsers::keyOf($asker),
            $question->locale,
            $question->timezone,
        ));
    }

    private static function announce(AssistantQuestion $question): void
    {
        if ($question->channel !== null) {
            broadcast(new DiscussionChanged($question->channel, $question->answer));
        }
    }
}
