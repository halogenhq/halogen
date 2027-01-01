<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Halogen\Network\PublicNetwork;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Date;

/**
 * The clients' Client ID Metadata Documents (draft-ietf-oauth-client-id-metadata-document).
 *
 * @internal
 */
final readonly class ClientDocuments
{
    private const int MOST = 5 * 1024;

    // A document that isn't fresh stands in while its URL can't be reached.
    private const int STALE = 86400;

    private const array SHARED_SECRETS = ['client_secret_post', 'client_secret_basic', 'client_secret_jwt'];

    public function __construct(private PublicFetch $fetch) {}

    /** HTTPS with a host name, no user info, a path other than / without dot segments, and no fragment. */
    public static function isUrl(string $clientId): bool
    {
        $parts = parse_url($clientId);
        $path = $parts['path'] ?? '';

        return ($parts['scheme'] ?? '') === 'https' && PublicNetwork::isName($parts['host'] ?? '') && ! isset($parts['user'], $parts['pass']) && ! isset($parts['user'])
            && ! str_contains($clientId, '#') && preg_match('/[\s\\\\\x00-\x1f\x7f]/', $clientId) === 0
            && strlen($path) > 1 && array_intersect(['.', '..'], explode('/', $path)) === [];
    }

    /**
     * What the document says of the client, as its row keeps it.
     *
     * @return array{name: string, client_uri: string|null, logo_uri: string|null, redirect_uris: non-empty-list<string>}
     *
     * @throws OAuthError
     */
    public function read(string $clientId): array
    {
        $key = 'halogen.oauth.client:'.Secret::hash($clientId);
        /** @var array{client: array{name: string, client_uri: string|null, logo_uri: string|null, redirect_uris: non-empty-list<string>}, until: int}|null $cached */
        $cached = Cache::get($key);
        if ($cached !== null && $cached['until'] > Date::now()->getTimestamp()) {
            return $cached['client'];
        }
        try {
            ['body' => $document, 'fresh' => $fresh] = $this->fetch->json($clientId, self::MOST);
        } catch (FetchRefused $refused) {
            throw OAuthError::client("the client's metadata document: {$refused->getMessage()}");
        } catch (FetchUnavailable $unavailable) {
            if ($cached !== null) {
                return $cached['client'];
            }
            report($unavailable);

            throw OAuthError::make('temporarily_unavailable', "the client's metadata document: {$unavailable->getMessage()}");
        }
        $client = self::parse($clientId, $document);
        Cache::put($key, ['client' => $client, 'until' => Date::now()->getTimestamp() + $fresh], $fresh + self::STALE);

        return $client;
    }

    public static function https(mixed $uri): ?string
    {
        return is_string($uri) && str_starts_with($uri, 'https://') ? $uri : null;
    }

    /**
     * @param  array<string, mixed>  $document
     * @return array{name: string, client_uri: string|null, logo_uri: string|null, redirect_uris: non-empty-list<string>}
     */
    private static function parse(string $clientId, array $document): array
    {
        $supported = $document['token_endpoint_auth_methods_supported'] ?? [];
        $methods = [$document['token_endpoint_auth_method'] ?? null, ...is_array($supported) ? $supported : []];
        $name = $document['client_name'] ?? null;
        $uris = $document['redirect_uris'] ?? null;
        $problem = match (true) {
            ($document['client_id'] ?? null) !== $clientId => "the document's client_id isn't the URL it came from",
            // The document is public.
            isset($document['client_secret']) || isset($document['client_secret_expires_at']) => 'the document holds a client secret',
            array_intersect(self::SHARED_SECRETS, array_filter($methods, is_string(...))) !== [] => 'the document names a client authentication method that rests on a shared secret',
            isset($document['jwks'], $document['jwks_uri']) => 'the document holds both jwks and jwks_uri',
            default => null,
        };
        if ($problem !== null) {
            throw OAuthError::client("the client's metadata document: {$problem}");
        }
        if (! RedirectUri::areOnes($uris)) {
            throw OAuthError::client("the client's metadata document: the document's redirect_uris aren't one to ten URIs, each HTTPS or HTTP on the loopback address, without a fragment");
        }

        return [
            'name' => self::name(is_string($name) ? $name : '', $clientId),
            'client_uri' => self::https($document['client_uri'] ?? null),
            'logo_uri' => self::https($document['logo_uri'] ?? null),
            'redirect_uris' => $uris,
        ];
    }

    public static function name(string $given, string $url): string
    {
        $name = mb_substr(trim($given), 0, 100);

        return $name === '' ? Client::hostOf($url) : $name;
    }
}
