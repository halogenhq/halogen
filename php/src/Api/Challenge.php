<?php

declare(strict_types=1);

namespace Halogen\Api;

use Halogen\Ai\ServerAddress;
use Illuminate\Http\Request;
use Illuminate\Routing\Route;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\UnauthorizedHttpException;

/**
 * RFC 6750's challenge, which leads to the metadata of what the request called (RFC 9728).
 *
 * @internal
 */
final class Challenge
{
    public const string METADATA = '.well-known/oauth-protected-resource';

    public static function unauthorized(Request $request, bool $hasToken): UnauthorizedHttpException
    {
        $challenge = 'Bearer resource_metadata="'.self::metadataUrl($request).'", scope="read"';

        return new UnauthorizedHttpException(
            $hasToken ? "{$challenge}, error=\"invalid_token\"" : $challenge,
            $hasToken
                ? 'The credential is unknown, expired, revoked or for another server: send a token that works here.'
                : 'Send a personal access token or an OAuth access token in an `Authorization: Bearer` header.',
        );
    }

    public static function ofScope(Request $request, string $scope): string
    {
        return "Bearer error=\"insufficient_scope\", scope=\"{$scope}\", resource_metadata=\"".self::metadataUrl($request).'"';
    }

    private static function metadataUrl(Request $request): string
    {
        $route = $request->route();
        $root = $route instanceof Route ? $route->defaults['root'] ?? '' : '';
        $tenant = $route instanceof Route ? $route->originalParameter('tenant') : null;
        abort_unless(is_string($root), Response::HTTP_NOT_FOUND);

        return ServerAddress::called($request, self::METADATA.'/'.str_replace('{tenant}', rawurlencode((string) $tenant), $root));
    }
}
