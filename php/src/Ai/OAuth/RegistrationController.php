<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Str;

/**
 * RFC 7591's registration of a client that has no metadata document.
 *
 * @internal
 */
final class RegistrationController
{
    private const int MOST = 64 * 1024;

    public function __invoke(Request $request, AuthorizationServer $server): JsonResponse
    {
        $body = $request->getContent();
        abort_if(strlen($body) > self::MOST, 413);
        $sent = json_decode($body, true);
        if (! is_array($sent) || array_is_list($sent)) {
            throw OAuthError::metadata('the body isn\'t a client\'s JSON metadata');
        }
        [$uris, $method, $grants, $responses, $name] = [$sent['redirect_uris'] ?? null, $sent['token_endpoint_auth_method'] ?? 'none', $sent['grant_types'] ?? ['authorization_code'], $sent['response_types'] ?? ['code'], $sent['client_name'] ?? ''];
        if (! RedirectUri::areOnes($uris)) {
            throw OAuthError::make('invalid_redirect_uri', 'a client registers one to ten redirect URIs, each HTTPS or HTTP on the loopback address, without a fragment');
        }
        match (true) {
            $method !== 'none' => throw OAuthError::metadata('every client is public: its `token_endpoint_auth_method` is `none`'),
            ! is_array($grants) || array_any($grants, fn (mixed $grant): bool => ! in_array($grant, ['authorization_code', 'refresh_token'], true)) => throw OAuthError::metadata('a client may use the authorization code and the refresh token alone'),
            ! is_array($responses) || array_any($responses, fn (mixed $type): bool => $type !== 'code') => throw OAuthError::metadata('the server issues authorization codes alone'),
            default => null,
        };
        $client = $server->save([
            'client_id' => 'halogen-client-'.Str::lower(Str::random(32)),
            'name' => ClientDocuments::name(is_string($name) ? $name : '', $uris[0]),
            'client_uri' => ClientDocuments::https($sent['client_uri'] ?? null),
            'logo_uri' => ClientDocuments::https($sent['logo_uri'] ?? null),
            'redirect_uris' => $uris,
            'is_registered' => true,
        ]);

        return new JsonResponse([
            'client_id' => $client->client_id,
            'client_id_issued_at' => $client->created_at->getTimestamp(),
            'client_name' => $client->name,
            'redirect_uris' => $client->redirect_uris,
            'token_endpoint_auth_method' => 'none',
            'grant_types' => array_values($grants),
            'response_types' => ['code'],
        ], 201, ['Cache-Control' => 'no-store']);
    }
}
