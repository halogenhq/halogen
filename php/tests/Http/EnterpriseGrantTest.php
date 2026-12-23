<?php

declare(strict_types=1);

use Firebase\JWT\JWT;
use Halogen\Ai\Grant;
use Halogen\Ai\OAuth\Client;
use Halogen\Ai\OAuth\Consent;
use Halogen\Ai\OAuth\Dns;
use Halogen\Ai\OAuth\EnterpriseGrant;
use Halogen\Ai\OAuth\Token;
use Halogen\Ai\OAuth\UserKey;
use Halogen\Ai\Server;
use Halogen\Events\AiClientAuthorized;
use Halogen\Events\AiGrantRefused;
use Halogen\Schema\AiScope;
use Halogen\Testing\FakeIdentityProvider;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Wire\Desk;
use Halogen\Tests\WireTestCase;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Str;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\call;
use function Pest\Laravel\getJson;
use function Pest\Laravel\postJson;
use function Pest\Laravel\travel;

uses(WireTestCase::class);

const IDP = 'https://idp.example';

/** The provider's signing key. */
function idpKey(string $name = 'first'): OpenSSLAsymmetricKey
{
    /** @var array<string, OpenSSLAsymmetricKey> $keys */
    static $keys = [];

    return $keys[$name] ??= openssl_pkey_new(['private_key_type' => OPENSSL_KEYTYPE_EC, 'curve_name' => 'prime256v1']) ?: throw new LogicException('OpenSSL makes no key.');
}

/**
 * @param  array<string, mixed>  $changes
 * @return array<string, mixed> The key as the provider's JWK set publishes it.
 */
function jwk(string $name = 'first', array $changes = []): array
{
    $details = openssl_pkey_get_details(idpKey($name));
    $point = is_array($details) && is_array($details['ec'] ?? null) ? $details['ec'] : [];
    $encoded = fn (string $axis): string => JWT::urlsafeB64Encode(str_pad(is_string($point[$axis] ?? null) ? $point[$axis] : '', 32, "\0", STR_PAD_LEFT));

    return ['kty' => 'EC', 'crv' => 'P-256', 'kid' => $name, 'use' => 'sig', 'alg' => 'ES256', 'x' => $encoded('x'), 'y' => $encoded('y'), ...$changes];
}

/** @param array<string, mixed> ...$keys */
function publishes(array ...$keys): void
{
    $dns = Mockery::mock(Dns::class);
    $dns->allows('isPinned')->andReturnTrue();
    $dns->allows('addresses')->andReturn(['93.184.215.14']);
    app()->instance(Dns::class, $dns);
    Http::preventStrayRequests();
    Http::fake([IDP.'/keys' => fn () => Http::response(['keys' => $keys])]);
}

function agent(): string
{
    $id = postJson('/wire/oauth/register', ['client_name' => 'Agent', 'redirect_uris' => ['http://127.0.0.1/callback']])->assertCreated()->json('client_id');

    return is_string($id) ? $id : '';
}

function verified(Editor $user): Editor
{
    $user->forceFill(['email_verified_at' => Date::now()])->save();

    return $user;
}

/**
 * @param  array<string, mixed>  $claims
 * @param  array<string, string>  $header
 */
function assertion(string $client, Editor $user, array $claims = [], array $header = [], string $key = 'first'): string
{
    $now = Date::now()->getTimestamp();

    return JWT::encode(array_filter([
        'iss' => IDP, 'sub' => 'ada', 'aud' => 'http://localhost/wire', 'client_id' => $client, 'jti' => Str::random(), 'iat' => $now, 'exp' => $now + 300,
        'tenant' => 'acme', 'email' => $user->email, 'email_verified' => true, 'scope' => 'read write openid', ...$claims,
    ], fn (mixed $claim): bool => $claim !== null), idpKey($key), 'ES256', $key, ['typ' => 'oauth-id-jag+jwt', ...$header]);
}

/** @return TestResponse<Response> */
function present(string $client, string $assertion, string $panel = 'wire'): TestResponse
{
    return call('POST', "/{$panel}/oauth/token", server: ['CONTENT_TYPE' => 'application/x-www-form-urlencoded'], content: http_build_query(['grant_type' => EnterpriseGrant::TYPE, 'client_id' => $client, 'assertion' => $assertion]));
}

it('gives a client a token of the MCP server for the user whom the provider names', function () {
    Event::fake([AiClientAuthorized::class]);
    publishes(jwk());
    [$ada, $client] = [verified((new Desk)->ada), agent()];

    $answer = present($client, assertion($client, $ada))->assertOk()->assertJsonPath('scope', 'read write')->assertJsonMissingPath('refresh_token');
    $token = Token::query()->sole();
    expect($token->resource)->toBe('http://localhost/wire/mcp')->and($token->user()->id)->toBe((string) $ada->id);
    Event::assertDispatched(AiClientAuthorized::class, fn (AiClientAuthorized $event): bool => $event->issuer === IDP);
    $access = $answer->json('access_token');
    getJson('/wire/forge/api/articles', ['Authorization' => 'Bearer '.(is_string($access) ? $access : '')])->assertUnauthorized();

    // The subject stays Ada's whatever her address becomes.
    $ada->update(['email' => 'countess@example.com']);
    present($client, assertion($client, $ada, ['email' => 'other@example.com']))->assertOk();
    Http::assertSentCount(1);

    getJson('/.well-known/oauth-authorization-server/wire')->assertOk()
        ->assertJsonPath('authorization_grant_profiles_supported', [EnterpriseGrant::PROFILE])
        ->assertJsonPath('grant_types_supported', ['authorization_code', 'refresh_token', EnterpriseGrant::TYPE]);
});

it('matches nobody by an address that either side left unverified, and creates no one', function () {
    publishes(jwk());
    [$ada, $client] = [(new Desk)->ada, agent()];
    $refused = fn (string $claim = 'sub', mixed $value = 'ada'): TestResponse => present($client, assertion($client, $ada, [$claim => $value]))->assertStatus(400)->assertJsonPath('error', 'access_denied');

    $refused();
    verified($ada);
    $refused('email_verified', null);
    $refused('email_verified', 'true');
    $refused('email', 'stranger@example.com');
    expect(Token::query()->count())->toBe(0)->and(Editor::query()->count())->toBe(1);

    $ada->update(['role' => 'reader']);
    present($client, assertion($client, $ada))->assertStatus(400)->assertJsonPath('error_description', 'the panel denies the assertion\'s user');
});

it('refuses an assertion for a reason of its own', function (string $claim, mixed $value, string $reason) {
    Event::fake([AiGrantRefused::class]);
    publishes(jwk());
    [$ada, $client] = [verified((new Desk)->ada), agent()];

    present($client, assertion($client, $ada, [$claim => $value instanceof Closure ? $value() : $value]))
        ->assertStatus(400)->assertJsonPath('error_description', $reason);
    expect(Token::query()->count())->toBe(0);
    Event::assertDispatched(AiGrantRefused::class, fn (AiGrantRefused $event): bool => $event->reason === $reason && $event->client === $client);
})->with([
    'issuer' => ['iss', 'https://evil.example', 'the assertion\'s issuer isn\'t the trusted one'],
    'audience' => ['aud', 'http://localhost/feed', 'the assertion\'s audience isn\'t this authorization server alone'],
    'audiences' => ['aud', ['http://localhost/wire', 'http://localhost/feed'], 'the assertion\'s claims are malformed'],
    'tenant' => ['tenant', 'other', 'the assertion\'s tenant isn\'t the trusted one'],
    'no tenant' => ['tenant', null, 'the assertion\'s tenant isn\'t the trusted one'],
    'client' => ['client_id', 'other', 'the assertion is for another client'],
    'expired' => ['exp', fn (): int => Date::now()->getTimestamp() - 61, 'the assertion expired'],
    'lifetime' => ['exp', fn (): int => Date::now()->getTimestamp() + 7200, 'the assertion is valid for longer than an hour'],
    'issued later' => ['iat', fn (): int => Date::now()->getTimestamp() + 120, 'the assertion isn\'t valid yet'],
    'starts later' => ['nbf', fn (): int => Date::now()->getTimestamp() + 120, 'the assertion isn\'t valid yet'],
    'no ID' => ['jti', '', 'the assertion has no jti or no subject'],
    'resource' => ['resource', 'http://localhost/wire/forge/api', 'the assertion is for another resource'],
    'scopes' => ['scope', 'openid email', 'none of the assertion\'s scopes is one of the panel\'s'],
    'no expiry' => ['exp', null, 'the assertion\'s claims are malformed'],
]);

it('takes a signature of the provider\'s own key and algorithms alone', function () {
    publishes(jwk(), jwk('sealing', ['use' => 'enc']), ['kty' => 'future', 'kid' => 'odd']);
    [$ada, $client] = [verified((new Desk)->ada), agent()];
    $refused = fn (string $jwt, string $reason): TestResponse => present($client, $jwt)->assertStatus(400)->assertJsonPath('error', 'invalid_grant')->assertJsonPath('error_description', $reason);

    $refused('nonsense', 'the assertion isn\'t a JWT');
    $refused(assertion($client, $ada, header: ['typ' => 'JWT']), 'the assertion\'s typ isn\'t oauth-id-jag+jwt');
    $refused(JWT::encode(['iss' => IDP], str_repeat('s', 32), 'HS256', 'first', ['typ' => 'oauth-id-jag+jwt']), 'the assertion\'s algorithm isn\'t one that the issuer is allowed');
    $refused(assertion($client, $ada, key: 'sealing'), 'no key of the issuer\'s verifies the assertion');
    $refused(assertion($client, $ada, key: 'stranger'), 'no key of the issuer\'s verifies the assertion');
    // The first unknown kid fetched the keys again, and the next one waits a minute.
    Http::assertSentCount(2);

    [$head, , $signature] = explode('.', assertion($client, $ada));
    $refused("{$head}.".explode('.', assertion($client, $ada, ['sub' => 'grace']))[1].".{$signature}", 'no key of the issuer\'s verifies the assertion');
    present($client, assertion($client, $ada, header: ['typ' => 'application/OAuth-ID-JAG+jwt']))->assertOk();
});

it('takes an assertion once, and one that another check refuses keeps its ID', function () {
    publishes(jwk());
    [$ada, $client] = [verified((new Desk)->ada), agent()];

    present($client, assertion($client, $ada, ['jti' => 'one', 'client_id' => 'other']))->assertStatus(400);
    present($client, $jwt = assertion($client, $ada, ['jti' => 'one']))->assertOk();
    present($client, $jwt)->assertStatus(400)->assertJsonPath('error_description', 'the assertion was already used');
    travel(5)->minutes();
    present($client, $jwt)->assertStatus(400)->assertJsonPath('error_description', 'the assertion was already used');
});

it('keeps the tenants that the user limited the client to', function () {
    publishes(jwk());
    [$desk, $client] = [new Desk, agent()];
    $ada = verified($desk->ada);
    Consent::query()->create(['panel' => 'wire', ...UserKey::of($ada)->columns(), 'oauth_client_id' => Client::query()->where('client_id', $client)->sole()->id, 'server' => Server::Mcp,
        ...Consent::columns(Grant::make(AiScope::Read)->inTenants(['forge']))]);

    present($client, assertion($client, $ada))->assertOk();
    expect(Token::query()->sole()->grant()->tenants)->toBe(['forge']);
});

it('waits for a provider whose keys can\'t be fetched', function () {
    [$ada, $client] = [verified((new Desk)->ada), agent()];
    $dns = Mockery::mock(Dns::class);
    $dns->allows('isPinned')->andReturnTrue();
    $dns->allows('addresses')->andReturn([]);
    app()->instance(Dns::class, $dns);

    present($client, assertion($client, $ada))->assertStatus(503)->assertJsonPath('error', 'temporarily_unavailable');
    present($client, '')->assertStatus(400)->assertJsonPath('error', 'invalid_request');
});

it('takes an assertion for the application\'s own address alone', function () {
    publishes(jwk());
    [$ada, $client] = [verified((new Desk)->ada), agent()];
    $sent = http_build_query(['grant_type' => EnterpriseGrant::TYPE, 'client_id' => $client, 'assertion' => assertion($client, $ada, ['aud' => 'https://staging.example/wire'])]);
    $server = ['CONTENT_TYPE' => 'application/x-www-form-urlencoded'];

    call('POST', 'https://staging.example/wire/oauth/token', server: $server, content: $sent)->assertStatus(421);
    call('POST', 'http://localhost/wire/oauth/token', server: $server, content: $sent)->assertStatus(400)->assertJsonPath('error', 'invalid_grant');
});

it('ends the tokens of a provider that takes a scope back', function () {
    publishes(jwk());
    [$ada, $client] = [verified((new Desk)->ada), agent()];
    present($client, assertion($client, $ada))->assertOk();
    present($client, assertion($client, $ada, ['scope' => 'read']))->assertOk();

    expect(Token::query()->whereNull('revoked_at')->sole()->grant()->abilities())->toBe(['read']);
});

it('takes what a fake provider signs, once it published its keys', function () {
    $company = FakeIdentityProvider::make(IDP, 'acme-2026')->publishKeys(IDP.'/keys');
    [$ada, $client] = [verified((new Desk)->ada), agent()];
    $claims = fn (string $id): array => [
        'sub' => 'ada', 'email' => $ada->email, 'email_verified' => true, 'aud' => 'http://localhost/wire', 'client_id' => $client, 'tenant' => 'acme',
        'scope' => 'read', 'jti' => $id, 'iat' => Date::now()->getTimestamp(), 'exp' => Date::now()->getTimestamp() + 300,
    ];

    present($client, $company->idJag($claims('one')))->assertOk()->assertJsonPath('scope', 'read');
    present($client, $company->idJag([...$claims('two'), 'iss' => 'https://evil.example']))->assertStatus(400);
    present($client, FakeIdentityProvider::make(IDP, 'acme-2026')->idJag($claims('three')))->assertStatus(400);
});
