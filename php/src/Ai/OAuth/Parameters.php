<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

/**
 * The parameters of an authorization or a token request. OAuth refuses one that is sent twice, and PHP's own reading
 * would keep the last.
 *
 * @internal
 */
final readonly class Parameters
{
    /** @param array<string, string> $sent */
    private function __construct(private array $sent) {}

    /**
     * @param  string  $encoded  A URL's query, or a form's body.
     *
     * @throws OAuthError
     */
    public static function parse(string $encoded): self
    {
        if (str_contains($encoded, ';') || preg_match('/%(?![0-9A-Fa-f]{2})/', $encoded) === 1 || ! mb_check_encoding(urldecode($encoded), 'UTF-8')) {
            throw OAuthError::request('the parameters are malformed');
        }
        $sent = [];
        foreach (array_filter(explode('&', $encoded), fn (string $pair): bool => $pair !== '') as $pair) {
            [$name, $value] = array_map(urldecode(...), [...explode('=', $pair, 2), '']);
            if (isset($sent[$name])) {
                throw OAuthError::request("the `{$name}` parameter is repeated");
            }
            $sent[$name] = $value;
        }

        return new self($sent);
    }

    /** One that is empty is absent. */
    public function get(string $name): string
    {
        return $this->sent[$name] ?? '';
    }

    public function has(string $name): bool
    {
        return isset($this->sent[$name]);
    }
}
