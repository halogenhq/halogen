<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Halogen\PanelDefinition;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Http\Response;

/** @internal */
final class TokenController
{
    private const int MOST = 64 * 1024;

    /** The token endpoint (RFC 6749, section 3.2). */
    public function issue(Request $request, AuthorizationServer $server, EnterpriseGrant $enterprise, PanelDefinition $panel): JsonResponse
    {
        $sent = self::form($request);
        // An identity provider's client may come before its document was ever read. For no other request that anyone may send
        // does the server read one.
        $isAsserted = $sent->get('grant_type') === EnterpriseGrant::TYPE && ($panel->programs->oauth->identityProvider ?? null) !== null;
        $client = $isAsserted ? $server->client($sent->get('client_id')) : $server->knownClient($sent->get('client_id'));
        OAuthLimits::hit($client);
        $resource = rtrim($sent->get('resource'), '/');
        $tokens = match ($sent->get('grant_type')) {
            'authorization_code' => match (true) {
                in_array('', [$sent->get('code'), $sent->get('redirect_uri'), $sent->get('code_verifier')], true) => throw OAuthError::request('the request needs `code`, `redirect_uri` and `code_verifier`'),
                $resource === '' => throw OAuthError::request('the request has no `resource`'),
                default => $server->exchange($client, $sent->get('code'), $sent->get('redirect_uri'), $sent->get('code_verifier'), $resource),
            },
            'refresh_token' => $sent->get('refresh_token') === ''
                ? throw OAuthError::request('the request has no `refresh_token`')
                : $server->refresh($client, $sent->get('refresh_token'), $sent->get('scope') === '' ? null : AuthorizationRequest::grant($sent->get('scope')), $resource),
            EnterpriseGrant::TYPE => $sent->get('assertion') === ''
                ? throw OAuthError::request('the request has no `assertion`')
                : $enterprise->issue($client, $sent->get('assertion'), $request->ip()),
            '' => throw OAuthError::request('the request has no `grant_type`'),
            default => throw OAuthError::make('unsupported_grant_type', 'the server issues tokens for authorization codes, refresh tokens and identity providers\' assertions'),
        };

        return new JsonResponse($tokens, headers: ['Cache-Control' => 'no-store']);
    }

    /** The revocation endpoint (RFC 7009), which tells a client nothing of a token that isn't its own. */
    public function revoke(Request $request, AuthorizationServer $server): Response
    {
        $sent = self::form($request);
        $client = $server->knownClient($sent->get('client_id'));
        if ($sent->get('token') === '') {
            throw OAuthError::request('the request has no `token`');
        }
        $server->revoke($client, $sent->get('token'));

        return new Response('', headers: ['Cache-Control' => 'no-store']);
    }

    /**
     * Every client is public, so one that sends a secret isn't known.
     *
     * @throws OAuthError
     */
    private static function form(Request $request): Parameters
    {
        if ($request->headers->has('Authorization')) {
            throw OAuthError::client('the server\'s clients are public and send no secret');
        }
        $body = $request->getContent();
        abort_if(strlen($body) > self::MOST, 413);
        if ($request->getContentTypeFormat() !== 'form') {
            throw OAuthError::request('the parameters are malformed');
        }
        $sent = Parameters::parse($body);
        if ($sent->has('client_secret')) {
            throw OAuthError::client('the server\'s clients are public and send no secret');
        }

        return $sent->get('client_id') === '' ? throw OAuthError::client('the request has no `client_id`') : $sent;
    }
}
