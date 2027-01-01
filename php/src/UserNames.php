<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Support\RecordKey;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;

/**
 * Names a user as the open panel's user menu does: what `userNameUsing()` gives, or else their `name`, their login or their
 * key. A plugin names the user who did something with it, such as who made a file.
 */
final readonly class UserNames
{
    /** @internal */
    public function __construct(private PanelDefinition $panel) {}

    public function of(Authenticatable $user): string
    {
        $attribute = fn (string $name): ?string => $user instanceof Model && is_string($value = $user->getAttribute($name)) ? $value : null;
        $accounts = $this->panel->accounts;

        return $accounts->userName !== null
            ? ($accounts->userName)($user)
            : $attribute('name') ?? $attribute($accounts->loginField) ?? (string) RecordKey::of($user->getAuthIdentifier());
    }
}
