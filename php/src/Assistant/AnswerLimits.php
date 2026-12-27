<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Illuminate\Cache\RateLimiter;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Cache\LockTimeoutException;
use Illuminate\Http\Exceptions\HttpResponseException;
use Illuminate\Support\Facades\Cache;

/**
 * How much one user asks the assistant, in their conversations and in the discussions together.
 *
 * @internal
 */
final readonly class AnswerLimits
{
    // When to ask again for a slot, which comes free as an answer ends.
    private const int BUSY_SECONDS = 10;

    // Long past one count, for the lock of a worker that died.
    private const int COUNT_SECONDS = 5;

    public function __construct(private PanelDefinition $panel, private RateLimiter $limiter, private TokenBudget $budget) {}

    /** Counts a question of the user's, or answers 429 with the words for it. */
    public function count(Authenticatable $user): void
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

    public function refuseBusy(): never
    {
        $this->refuse(self::BUSY_SECONDS, 'errors.descriptions.too_many_requests');
    }

    private function refuse(int $seconds, string $message): never
    {
        throw new HttpResponseException(response()->json(['message' => Catalog::current()->message($message)], 429, ['Retry-After' => $seconds]));
    }
}
