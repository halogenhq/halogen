<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Halogen\PanelDefinition;
use Halogen\Schema\AiScope;
use Illuminate\Http\JsonResponse;

/**
 * RFC 8414's metadata of the authorization server.
 *
 * @internal
 */
final class ServerMetadataController
{
    public function __invoke(PanelDefinition $panel): JsonResponse
    {
        $issuer = $panel->serverUrl();
        $isEnterprise = ($panel->programs->oauth->identityProvider ?? null) !== null;

        return new JsonResponse([
            'issuer' => $issuer,
            'authorization_endpoint' => $panel->serverUrl('oauth/authorize'),
            'token_endpoint' => $panel->serverUrl('oauth/token'),
            'revocation_endpoint' => $panel->serverUrl('oauth/revoke'),
            ...($panel->programs->oauth->registersClients ?? false ? ['registration_endpoint' => $panel->serverUrl('oauth/register')] : []),
            'scopes_supported' => array_column(AiScope::cases(), 'value'),
            'response_types_supported' => ['code'],
            'response_modes_supported' => ['query'],
            'grant_types_supported' => ['authorization_code', 'refresh_token', ...($isEnterprise ? [EnterpriseGrant::TYPE] : [])],
            ...($isEnterprise ? ['authorization_grant_profiles_supported' => [EnterpriseGrant::PROFILE]] : []),
            'code_challenge_methods_supported' => ['S256'],
            // Every client is public.
            'token_endpoint_auth_methods_supported' => ['none'],
            'revocation_endpoint_auth_methods_supported' => ['none'],
            'client_id_metadata_document_supported' => true,
            'authorization_response_iss_parameter_supported' => true,
        ], headers: ['Cache-Control' => 'public, max-age=3600']);
    }
}
