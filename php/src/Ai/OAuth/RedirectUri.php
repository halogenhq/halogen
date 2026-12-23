<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

/**
 * Where the server may send a user back to a client: HTTPS, or HTTP on the loopback address, without a fragment.
 *
 * @internal
 */
final class RedirectUri
{
    private const int MOST = 10;

    private const array LOOPBACK = ['127.0.0.1', '[::1]', 'localhost'];

    public static function isOne(mixed $uri): bool
    {
        if (! is_string($uri) || preg_match('/[#\s\\\\\x00-\x1f\x7f]/', $uri) === 1) {
            return false;
        }
        $parts = parse_url($uri);
        [$scheme, $host] = [strtolower($parts['scheme'] ?? ''), $parts['host'] ?? ''];

        return $host !== '' && ($scheme === 'https' || $scheme === 'http' && in_array($host, self::LOOPBACK, true));
    }

    /** @phpstan-assert-if-true non-empty-list<string> $uris */
    public static function areOnes(mixed $uris): bool
    {
        return is_array($uris) && $uris !== [] && array_is_list($uris) && count($uris) <= self::MOST && array_all($uris, self::isOne(...));
    }

    /**
     * With the answer's parameters, the request's state and the issuer (RFC 9207).
     *
     * @param  array<string, string>  $answer
     */
    public static function answer(string $uri, string $state, string $issuer, array $answer): string
    {
        $query = http_build_query([...$answer, ...($state === '' ? [] : ['state' => $state]), 'iss' => $issuer]);

        return $uri.(str_contains($uri, '?') ? '&' : '?').$query;
    }
}
