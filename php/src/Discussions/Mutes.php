<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Halogen\PanelDefinition;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\DatabaseManager;
use Illuminate\Database\Query\Builder;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Str;

/**
 * What the users muted in the panel: a thread by the ID of its first message, or without one the discussions' emails.
 *
 * @internal
 */
final readonly class Mutes
{
    public const string TABLE = 'halogen_discussion_mutes';

    public function __construct(private DatabaseManager $databases, private PanelDefinition $panel) {}

    public function mute(Authenticatable $user, ?string $thread = null): void
    {
        if (! $this->isMuted($user, $thread)) {
            $this->table()->upsert([
                'id' => (string) Str::ulid(), 'panel' => $this->panel->address(), 'user_id' => $user->getAuthIdentifier(), 'thread_id' => $thread, 'created_at' => Date::now(),
            ], ['user_id', 'panel', 'thread_id'], ['created_at']);
        }
    }

    public function unmute(Authenticatable $user, ?string $thread = null): void
    {
        $this->of($user)->where('thread_id', $thread)->delete();
    }

    /** Never, where the panel keeps no mutes. */
    public function isMuted(Authenticatable $user, ?string $thread = null): bool
    {
        return $this->panel->collaboration->keepsMutes && $this->of($user)->where('thread_id', $thread)->exists();
    }

    /**
     * @param  list<string>  $threads
     * @return list<string> Those that the user muted.
     */
    public function muted(Authenticatable $user, array $threads): array
    {
        return $threads === [] ? [] : array_values(array_filter($this->of($user)->whereIn('thread_id', $threads)->pluck('thread_id')->all(), is_string(...)));
    }

    private function table(): Builder
    {
        return $this->databases->connection()->table(self::TABLE);
    }

    private function of(Authenticatable $user): Builder
    {
        return $this->table()->where('user_id', $user->getAuthIdentifier())->where('panel', $this->panel->address());
    }
}
