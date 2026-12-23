<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Closure;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Context;

/**
 * The call whose run an undo takes back, so that the conversation tells what became of it.
 *
 * @internal
 */
final readonly class UndoOrigin
{
    private const string KEY = 'halogen.assistant.call';

    private const int LOCK_SECONDS = 60;

    private const int WAIT_SECONDS = 10;

    /** @param string $question The ID of the user's message that the call answers. */
    public function __construct(public string $conversation, public string $question, public string $call) {}

    public static function current(): ?self
    {
        return self::read(Context::getHidden(self::KEY));
    }

    public static function read(mixed $kept): ?self
    {
        $kept = Fields::of($kept);
        [$conversation, $question, $call] = [$kept->textOr('conversation'), $kept->textOr('question'), $kept->textOr('call')];

        return $conversation === null || $question === null || $call === null ? null : new self($conversation, $question, $call);
    }

    /** @return array{conversation: string, question: string, call: string} */
    public function toArray(): array
    {
        return ['conversation' => $this->conversation, 'question' => $this->question, 'call' => $this->call];
    }

    /**
     * @template TResult
     *
     * @param  Closure(): TResult  $run
     * @return TResult
     */
    public function during(Closure $run): mixed
    {
        Context::addHidden(self::KEY, $this->toArray());
        try {
            return $run();
        } finally {
            Context::forgetHidden(self::KEY);
        }
    }

    /**
     * Runs an undo while no other marks a call of the same answer, whose marks one row keeps.
     *
     * @template TResult
     *
     * @param  Closure(): TResult  $undo
     * @return TResult
     */
    public static function marking(?self $call, Closure $undo): mixed
    {
        return $call === null ? $undo() : Cache::lock("halogen.assistant.undone:{$call->question}", self::LOCK_SECONDS)->block(self::WAIT_SECONDS, $undo);
    }
}
