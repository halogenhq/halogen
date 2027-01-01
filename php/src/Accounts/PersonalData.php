<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Ai\AccessToken;
use Halogen\Ai\OAuth\Code;
use Halogen\Ai\OAuth\Consent;
use Halogen\Ai\OAuth\Identity;
use Halogen\Ai\OAuth\Token;
use Halogen\Ai\OAuth\UserKey;
use Halogen\Discussions\Messages;
use Halogen\Eloquent\UserTable;
use Halogen\Http\UserNotifications;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\DatabaseManager;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Query\Builder;
use InvalidArgumentException;

/** What the panels keep about their users, in tables of Halogen's own. */
final readonly class PersonalData
{
    public function __construct(private Panels $panels, private DatabaseManager $databases, private Messages $messages, private UserNotifications $notifications) {}

    /**
     * Erases a user from every table that their panels keep, in one transaction: deletes what is theirs, empties the
     * messages that they wrote, takes them out of the mentions of the others, and clears their ID from the activity
     * log. Their own row stays, and so does what others wrote about them. Call it before you delete the user. A user
     * who deletes their own account is forgotten without a call.
     *
     * @param  class-string<Model>  $model  The model of the users, such as `User::class`.
     * @return array<string, int> How many rows it deleted or cleared, by what they hold.
     */
    public function forget(string $model, int|string $id): array
    {
        $user = new $model;
        if (! $user instanceof Authenticatable) {
            throw new InvalidArgumentException("[{$model}] is no model of users.");
        }
        if (in_array($user->getKeyType(), ['int', 'integer'], true) && filter_var($id, FILTER_VALIDATE_INT) === false) {
            throw new InvalidArgumentException("[{$id}] isn't the key of a [{$model}]: give the ID as the users' table holds it.");
        }
        $user->setAttribute($user->getKeyName(), $id);
        $panels = array_values(array_filter($this->panels->all(), fn (PanelDefinition $panel): bool => $panel->userModel() === $model));

        return $this->databases->connection()->transaction(fn (): array => [
            ...$this->forgetRows($panels, $id),
            ...$this->forgetPrograms($panels, UserKey::of($user)),
            ...(array_any($panels, fn (PanelDefinition $panel): bool => $panel->notifications->isStored) ? ['notifications' => $this->notifications->of($user)->toBase()->delete()] : []),
            ...$this->forgetActor($panels, $id),
        ]);
    }

    /**
     * @param  list<PanelDefinition>  $panels
     * @return array<string, int>
     */
    private function forgetRows(array $panels, int|string $id): array
    {
        $forgotten = [];
        foreach (UserTable::cases() as $table) {
            if (! array_any($panels, $table->isKeptBy(...))) {
                continue;
            }
            $rows = fn (): Builder => $this->in($panels, $this->databases->connection()->table($table->value))->where('user_id', $id);
            if ($table === UserTable::Conversations) {
                // SQLite may leave the foreign keys alone.
                $this->databases->connection()->table('halogen_conversation_messages')->whereIn('conversation_id', $rows()->select('id'))->delete();
            }
            $forgotten[$table->holds()] = $table === UserTable::Discussions
                ? $this->messages->forgetUser(fn (): Builder => $this->in($panels, $this->databases->connection()->table($table->value)), $id)
                : $rows()->delete();
        }

        return $forgotten;
    }

    /**
     * @param  list<PanelDefinition>  $panels
     * @return array<string, int>
     */
    private function forgetPrograms(array $panels, UserKey $user): array
    {
        $forgotten = [];
        if (array_any($panels, fn (PanelDefinition $panel): bool => $panel->programs->hasTokens)) {
            $forgotten['access tokens'] = AccessToken::query()->where('tokenable_type', $user->type)->where('tokenable_id', $user->id)->toBase()->delete();
        }
        if (array_any($panels, fn (PanelDefinition $panel): bool => $panel->programs->oauth !== null)) {
            $forgotten['connected apps'] = 0;
            foreach ([Code::class, Token::class, Consent::class, Identity::class] as $model) {
                $forgotten['connected apps'] += $model::query()->where($user->columns())->toBase()->delete();
            }
        }

        return $forgotten;
    }

    /**
     * @param  list<PanelDefinition>  $panels
     * @return array<string, int>
     */
    private function forgetActor(array $panels, int|string $id): array
    {
        $cleared = [];
        foreach ($panels as $panel) {
            $model = $panel->activityLog?->model;
            if ($model !== null && ! isset($cleared[$model])) {
                $cleared[$model] = $this->in($panels, $model::query()->toBase())->where('user_id', (string) $id)->update(['user_id' => null]);
            }
        }

        return $cleared === [] ? [] : ['activity log entries' => array_sum($cleared)];
    }

    /**
     * The rows of the panels, where others have users of another model, whose keys may be the same.
     *
     * @param  list<PanelDefinition>  $panels
     */
    private function in(array $panels, Builder $query): Builder
    {
        if (count($panels) === count($this->panels->all())) {
            return $query;
        }

        return $query->where(function (Builder $query) use ($panels): void {
            foreach ($panels as $panel) {
                // A tenant's place is under its panel's ID, and the discussions go by the panel's address.
                $query->orWhereIn('panel', [$panel->id, $panel->address()])->orWhereLike('panel', addcslashes($panel->id, '%_\\').'/%');
            }
        });
    }
}
