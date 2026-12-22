<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelDefinition;
use Illuminate\Cache\RateLimiter;
use Illuminate\Http\Request;
use Illuminate\Support\Str;
use Symfony\Component\HttpFoundation\IpUtils;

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
     * Counts an attempt before its password is checked, so that several at once can't all pass.
     *
     * @return ?int The seconds to wait, over a limit.
     */
    public function attempt(Request $request, string $login): ?int
    {
        [$own, $network] = $this->keys($request, $login);
        $waits = [];
        foreach ([$own => self::PER_MINUTE, $network => $this->panel->loginRateLimit] as $key => $limit) {
            if ($this->limiter->hit($key) > $limit) {
                $waits[] = $this->limiter->availableIn($key);
            }
        }

        return $waits === [] ? null : max(1, ...$waits);
    }

    /** Takes back the attempt that logged in, since the network's limit counts failures alone. */
    public function forgive(Request $request, string $login): void
    {
        [$own, $network] = $this->keys($request, $login);
        $this->limiter->clear($own);
        $this->limiter->decrement($network);
    }

    /** @return array{string, string} */
    private function keys(Request $request, string $login): array
    {
        // An IPv6 network is a /64, which one customer has whole.
        $network = IpUtils::anonymize($request->ip() ?? '::', v4Bytes: 0);
        // A database's collation takes `É` for `e`.
        $login = Str::lower(Str::transliterate(trim($login)));

        return array_map(
            fn (string $of): string => "halogen-login:{$this->panel->id}:".hash('sha256', $of),
            ["{$login}|{$network}", $network],
        );
    }
}
