<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Carbon\CarbonImmutable;
use Halogen\PanelDefinition;
use Illuminate\Database\ConnectionInterface;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Date;

/**
 * What the user's answers took today, which a deleted conversation doesn't give back.
 *
 * @internal
 */
final readonly class TokenBudget
{
    private const string TABLE = 'halogen_conversation_tokens';

    public function __construct(private PanelDefinition $panel) {}

    public function isSpent(): bool
    {
        $budget = $this->panel->assistant?->dailyTokenBudget;

        return $budget !== null && (int) $this->connection()->table(self::TABLE)->where($this->day())->sum('tokens') >= $budget;
    }

    public function spend(int $tokens): void
    {
        if ($tokens > 0) {
            $this->connection()->table(self::TABLE)->insertOrIgnore([...$this->day(), 'tokens' => 0]);
            $this->connection()->table(self::TABLE)->where($this->day())->increment('tokens', $tokens);
        }
    }

    /** Drops the days before today, which no budget reads. A user's day may still go on elsewhere, so it keeps one more. */
    public function prune(): void
    {
        $this->connection()->table(self::TABLE)->where('panel', $this->panel->id)->where('day', '<', $this->now()->subDay()->toDateString())->delete();
    }

    public function secondsLeft(): int
    {
        $now = $this->now();

        return max(1, (int) ceil($now->diffInSeconds($now->addDay()->startOfDay(), true)));
    }

    /** @return array{panel: string, user_id: int|string|null, day: string} */
    private function day(): array
    {
        return ['panel' => $this->panel->id, 'user_id' => Auth::id(), 'day' => $this->now()->toDateString()];
    }

    // The panel's day and no user's own, since a timezone that they pick would start another.
    private function now(): CarbonImmutable
    {
        return Date::now()->toImmutable()->setTimezone($this->panel->timezone ?? config()->string('app.timezone'));
    }

    private function connection(): ConnectionInterface
    {
        return (new Conversation)->getConnection();
    }
}
