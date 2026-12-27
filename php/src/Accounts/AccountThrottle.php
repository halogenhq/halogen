<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Illuminate\Cache\RateLimiter;
use Illuminate\Http\Request;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;
use Normalizer;
use Symfony\Component\HttpFoundation\IpUtils;

/** @internal */
final readonly class AccountThrottle
{
    public function __construct(private RateLimiter $limiter, private PanelDefinition $panel) {}

    /** An IPv6 network is a /64, which one customer has whole. */
    public static function network(Request $request): string
    {
        // By position, since Symfony 7.4 reads the bytes from its unnamed arguments.
        return IpUtils::anonymize($request->ip() ?? '::', 0);
    }

    /**
     * A database's collation takes `É` for `e`, and passes over the characters that don't show. A letter without an
     * ASCII form stays, so that the logins of other scripts keep limits of their own.
     */
    public static function login(string $login): string
    {
        $login = mb_scrub($login);
        $spelled = Normalizer::normalize($login, Normalizer::FORM_KD);
        $letters = (string) preg_replace('/[\p{M}\p{C}]+/u', '', is_string($spelled) ? $spelled : $login);

        return Str::lower(trim((string) preg_replace_callback('/[^\x00-\x7F]/u', self::ascii(...), $letters)));
    }

    /** @param array<string> $letter */
    private static function ascii(array $letter): string
    {
        return Str::ascii($letter[0]) ?: $letter[0];
    }

    /**
     * Counts a request of the network, and of the login where it names one, before anything of it is read.
     *
     * @throws ValidationException
     */
    public function attempt(Request $request, string $flow, int $perMinute, bool $isByLogin = false, string $field = 'email'): void
    {
        $login = $isByLogin ? $request->input($field) : null;
        $waits = [$this->hit($flow, self::network($request), $perMinute), is_string($login) ? $this->hit($flow, self::login($login), $perMinute) : null];
        self::refuse($field, max($waits));
    }

    /** @return ?int The seconds to wait, over the limit. */
    public function hit(string $flow, string $by, int $limit, int $seconds = 60): ?int
    {
        $key = $this->key($flow, $by);

        return $this->limiter->increment($key, $seconds) > $limit ? max(1, $this->limiter->availableIn($key)) : null;
    }

    public function clear(string $flow, string $by): void
    {
        $this->limiter->clear($this->key($flow, $by));
    }

    /** Takes back a request that a limit of failures doesn't count. */
    public function forgive(string $flow, string $by): void
    {
        $this->limiter->decrement($this->key($flow, $by));
    }

    /** @throws ValidationException */
    public static function refuse(string $field, ?int $wait): void
    {
        if ($wait !== null) {
            throw ValidationException::withMessages([$field => Catalog::current()->choice('auth.throttled', $wait)]);
        }
    }

    private function key(string $flow, string $by): string
    {
        return "halogen-{$flow}:{$this->panel->id}:".hash('sha256', $by);
    }
}
