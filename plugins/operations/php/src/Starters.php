<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\CurrentPanel;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Facades\Auth;

/** Who started the runs. */
final readonly class Starters
{
    public function __construct(private Recorder $recorder) {}

    /**
     * The name of who started each, by the run's ID. One whose panel has other users goes by the key, which is someone
     * else's here.
     *
     * @param  Collection<int, FinishedJob>  $runs
     * @return array<int, string>
     */
    public function of(Collection $runs): array
    {
        $users = $this->recorder->usersOf(CurrentPanel::id());
        $ours = $runs->filter(fn (FinishedJob $run): bool => $users !== null && $this->recorder->usersOf($run->panel) === $users);
        $names = $this->names($ours->pluck('user_id')->all());
        $starters = [];
        foreach ($runs as $run) {
            if ($run->user_id !== null) {
                $starters[$run->id] = $ours->contains($run) ? $names[$run->user_id] : $run->user_id;
            }
        }

        return $starters;
    }

    /**
     * Those who started the current panel's actions and tasks, by name.
     *
     * @return array<string> The names, by key.
     */
    public function all(): array
    {
        $names = $this->names(FinishedJob::query()
            ->whereIn('kind', [RunKind::Action, RunKind::Task])
            ->where('panel', CurrentPanel::id())
            ->distinct()
            ->pluck('user_id')
            ->all());
        asort($names);

        return $names;
    }

    /**
     * @param  array<mixed>  $keys
     * @return array<string>
     */
    private function names(array $keys): array
    {
        $users = $this->recorder->usersOf(CurrentPanel::id());
        $provider = $users === null ? null : Auth::createUserProvider($users);
        $names = [];
        foreach (array_unique(array_filter($keys, is_string(...))) as $key) {
            $user = $provider?->retrieveById($key);
            $names[$key] = $user === null ? $key : self::name($user, $key);
        }

        return $names;
    }

    private static function name(Authenticatable $user, string $key): string
    {
        $name = data_get($user, 'name');

        return is_string($name) && $name !== '' ? $name : $key;
    }
}
