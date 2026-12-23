<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Halogen\PanelDefinition;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use LogicException;

/**
 * A user as the tables of programs name them.
 *
 * @internal
 */
final readonly class UserKey
{
    public function __construct(public string $type, public string $id) {}

    public static function of(Authenticatable $user): self
    {
        $id = $user->getAuthIdentifier();

        return $user instanceof Model && (is_int($id) || is_string($id))
            ? new self($user->getMorphClass(), (string) $id)
            : throw new LogicException('Programs act as a user that Eloquent loads.');
    }

    /** The panel's user, or null for one who is gone or whom another guard loads. */
    public function find(PanelDefinition $panel): (Authenticatable&Model)|null
    {
        $user = Auth::createUserProvider(config()->string("auth.guards.{$panel->guard}.provider"))?->retrieveById($this->id);

        return $user instanceof Model && $user->getMorphClass() === $this->type ? $user : null;
    }

    /** @return array{user_type: string, user_id: string} */
    public function columns(): array
    {
        return ['user_type' => $this->type, 'user_id' => $this->id];
    }
}
