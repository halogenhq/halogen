<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelDefinition;
use Illuminate\Cache\RateLimiter;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Hashing\Hasher;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Symfony\Component\HttpKernel\Exception\TooManyRequestsHttpException;

/**
 * Checks what a form takes as the user's current password, a few times a minute, so that an open session can't be used
 * to guess it.
 *
 * @internal
 */
#[Scoped]
final readonly class CurrentPassword
{
    private const int PER_MINUTE = 5;

    public function __construct(private RateLimiter $limiter, private Hasher $hasher, private PanelDefinition $panel) {}

    /** @throws TooManyRequestsHttpException */
    public function isCurrent(string $password): bool
    {
        $user = Auth::user();
        if (! $user instanceof Authenticatable) {
            return false;
        }
        $id = $user->getAuthIdentifier();
        $key = "halogen-password:{$this->panel->id}:".(is_scalar($id) ? $id : '');
        // Counted before the check, so that several at once can't all pass.
        if ($this->limiter->increment($key) > self::PER_MINUTE) {
            throw new TooManyRequestsHttpException(max(1, $this->limiter->availableIn($key)));
        }

        $isCurrent = $this->hasher->check($password, (string) $user->getAuthPassword());
        if ($isCurrent) {
            request()->attributes->set(self::class, $id);
        }

        return $isCurrent;
    }

    /** Whether this request itself gave the user's password. */
    public static function isGiven(Request $request, Authenticatable $user): bool
    {
        return $request->attributes->get(self::class) === $user->getAuthIdentifier() && $user->getAuthIdentifier() !== null;
    }
}
