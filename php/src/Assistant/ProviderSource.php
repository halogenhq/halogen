<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Illuminate\Contracts\Auth\Authenticatable;
use InvalidArgumentException;
use Laravel\Ai\AiManager;
use Laravel\Ai\Contracts\Providers\TextProvider;
use Laravel\Ai\Enums\Lab;
use LogicException;

/**
 * The provider that answers a user, for which the test kit puts its own.
 *
 * @internal
 */
class ProviderSource
{
    public function of(Assistant $assistant, Authenticatable $user): ?TextProvider
    {
        if ($assistant->providerUsing !== null) {
            /** @var TextProvider|null */
            return ($assistant->providerUsing)($user);
        }

        return $assistant->provider === null ? null : self::named($assistant->provider);
    }

    /** One of `config/ai.php`. Null where it has none of the name, which the panel's check tells. */
    public static function named(Lab|string $name): ?TextProvider
    {
        try {
            return app(AiManager::class)->textProvider($name instanceof Lab ? $name->value : $name);
        } catch (InvalidArgumentException|LogicException) {
            return null;
        }
    }
}
