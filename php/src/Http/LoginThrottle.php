<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Accounts\AccountThrottle;
use Halogen\PanelDefinition;
use Illuminate\Cache\RateLimiter;
use Illuminate\Http\Request;

/**
 * Counts the failed logins of one login on a network, and of a network whatever the login, so that it can't try one
 * password on many accounts.
 *
 * @internal
 */
final readonly class LoginThrottle
{
    private const int PER_MINUTE = 5;

    public function __construct(private RateLimiter $limiter, private PanelDefinition $panel) {}

    /**
     * Counts an attempt before it's checked, so that several at once can't all pass.
     *
     * @param  string|null  $login  Null for a passkey's, which names none.
     * @return ?int The seconds to wait, over a limit.
     */
    public function attempt(Request $request, ?string $login): ?int
    {
        $waits = [];
        foreach ($this->keys($request, $login) as $key => $limit) {
            if ($this->limiter->increment($key) > $limit) {
                $waits[] = $this->limiter->availableIn($key);
            }
        }

        return $waits === [] ? null : max(1, ...$waits);
    }

    /** Takes back the attempt that logged in, since the network's limit counts failures alone. */
    public function forgive(Request $request, ?string $login): void
    {
        $keys = array_keys($this->keys($request, $login));
        $this->limiter->decrement(array_pop($keys));
        array_map($this->limiter->clear(...), $keys);
    }

    /** @return non-empty-array<string, int> The limit of each, the network's own last. */
    private function keys(Request $request, ?string $login): array
    {
        $network = AccountThrottle::network($request);
        $key = fn (string $of): string => "halogen-login:{$this->panel->id}:".hash('sha256', $of);

        return [
            ...($login === null ? [] : [$key(AccountThrottle::login($login)."|{$network}") => self::PER_MINUTE]),
            $key($network) => $this->panel->loginRateLimit,
        ];
    }
}
