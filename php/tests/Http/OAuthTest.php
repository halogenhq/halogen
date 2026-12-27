<?php

declare(strict_types=1);

use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Ai\AccessToken;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\ActingPrograms;
use Halogen\Ai\Grant;
use Halogen\Ai\OAuth\Client;
use Halogen\Ai\OAuth\Code;
use Halogen\Ai\OAuth\Consent;
use Halogen\Ai\OAuth\Dns;
use Halogen\Ai\OAuth\FetchRefused;
use Halogen\Ai\OAuth\FetchUnavailable;
use Halogen\Ai\OAuth\PublicFetch;
use Halogen\Ai\OAuth\Token;
use Halogen\Events\AccessTokenCreated;
use Halogen\Events\AccessTokenRevoked;
use Halogen\Events\AiClientAuthorized;
use Halogen\Events\AiClientRevoked;
use Halogen\Events\AiScopeElevated;
use Halogen\Schema\AiScope;
use Halogen\Testing\HalogenPage;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Wire\Desk;
use Halogen\Tests\WireTestCase;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Exceptions;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Str;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\call;
use function Pest\Laravel\delete;
use function Pest\Laravel\flushSession;
use function Pest\Laravel\get;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;
use function Pest\Laravel\travel;
use function Pest\Laravel\withCredentials;

uses(WireTestCase::class);

function registered(): string
{
    $id = postJson('/wire/oauth/register', ['client_name' => 'Claude', 'redirect_uris' => [CALLBACK]])->assertCreated()->json('client_id');

    return is_string($id) ? $id : '';
}

/** In a session of their own, which their cookie names. */
function signIn(Editor $user): void
{
    flushSession();
    withCredentials()->withCookie(config()->string('session.cookie'), Str::random(40));
    actingAs($user);
}

/** @return array<string, string> What the client reads of where the user came back. */
function cameBack(string $url): array
{
    expect($url)->toStartWith(CALLBACK.'?');
    parse_str((string) parse_url($url, PHP_URL_QUERY), $answer);

    /** @var array<string, string> */
    return $answer;
}

/**
 * The page's request, answered.
 *
 * @param  array<string, mixed>  $answer
 * @return array<string, string>
 */
function answered(string $url, array $answer): array
{
    $page = HalogenPage::from(get($url)->assertOk());
    post('/wire/confirm-password', ['password' => 'secret-password'])->assertRedirect();

    return cameBack((string) postJson('/wire/oauth/authorize', ['request' => $page->props->request, 'allow' => true, 'scopes' => ['read'], ...$answer])->assertStatus(303)->headers->get('Location'));
}

/**
 * @param  array<string, string>  $form
 * @return TestResponse<Response>
 */
function askToken(array $form, string $endpoint = 'token'): TestResponse
{
    return call('POST', "/wire/oauth/{$endpoint}", server: ['CONTENT_TYPE' => 'application/x-www-form-urlencoded'], content: http_build_query($form));
}

/** @return TestResponse<Response> */
function exchange(string $client, string $code, string $resource = FORGE_API): TestResponse
{
    return askToken(['grant_type' => 'authorization_code', 'client_id' => $client, 'code' => $code, 'redirect_uri' => CALLBACK, 'code_verifier' => str_repeat('v', 43), 'resource' => $resource]);
}

/** @return array{access_token: string, refresh_token: string, scope: string} */
function tokensFor(Editor $user, string $client, string $scope = 'read'): array
{
    signIn($user);
    $back = answered(authorizeUrl($client, ['scope' => $scope]), ['scopes' => array_map(fn (string $one): string => explode(':', $one)[0], explode(' ', $scope))]);
    /** @var array{access_token: string, refresh_token: string, scope: string} */
    $tokens = exchange($client, $back['code'])->assertOk()->json();

    return $tokens;
}

it('lets a client work where and as far as the user allowed it', function () {
    Event::fake([AiClientAuthorized::class, AiScopeElevated::class]);
    $desk = new Desk;
    $client = registered();
    signIn($desk->ada);
    $page = HalogenPage::from(get(authorizeUrl($client, ['scope' => 'read write:articles']))->assertOk()
        ->assertHeader('X-Frame-Options', 'DENY')->assertHeader('Content-Security-Policy', "frame-ancestors 'none'")->assertHeader('Cache-Control', 'no-store, private'));
    expect($page->component)->toBe('Halogen/OAuth/Authorize')
        ->and(data_get($page->props, 'client.host'))->toBe('127.0.0.1')
        ->and(data_get($page->props, 'server.label'))->toBe('HTTP API of Forge')
        ->and(data_get($page->props, 'scopes.*.scope'))->toBe(['read', 'write'])
        ->and(data_get($page->props, 'selectedResources'))->toBe(['articles'])
        ->and(data_get($page->props, 'isStepUp'))->toBeFalse();

    $back = answered(authorizeUrl($client, ['scope' => 'read write:articles delete']), ['scopes' => ['read', 'write']]);
    expect($back)->toHaveKeys(['code', 'state', 'iss'])->and($back['state'])->toBe('xyz')->and($back['iss'])->toBe('http://localhost/wire');
    $tokens = exchange($client, $back['code'])->assertOk()->assertHeader('Cache-Control', 'no-store, private')->assertJsonPath('scope', 'read write:articles')->assertJsonPath('expires_in', 3600)->json();
    $token = data_get($tokens, 'access_token');
    assert(is_string($token));

    WireTestCase::wire($token, 'GET', '/wire/forge/api/articles')->assertOk();
    WireTestCase::wire($token, 'PATCH', "/wire/forge/api/issues/{$desk->issue->id}", ['attributes' => ['title' => 'X']], ['If-Match' => '*'])->assertForbidden();
    WireTestCase::wire($token, 'DELETE', "/wire/forge/api/articles/{$desk->article->id}", headers: ['If-Match' => '*'])->assertForbidden();
    // Bound to one tenant's API.
    WireTestCase::wire($token, 'GET', '/wire/anvil/api/articles')->assertUnauthorized();
    Event::assertDispatched(AiClientAuthorized::class, fn (AiClientAuthorized $event): bool => $event->client === $client && $event->abilities === ['read', 'write:articles']);

    // What the user allowed already asks for nothing.
    expect(cameBack((string) get(authorizeUrl($client))->assertStatus(303)->headers->get('Location')))->toHaveKey('code');
    $wider = HalogenPage::from(get(authorizeUrl($client, ['scope' => 'read delete']))->assertOk());
    expect(data_get($wider->props, 'isStepUp'))->toBeTrue()->and(data_get($wider->props, 'scopes.*.isGranted'))->toBe([true, false]);
    answered(authorizeUrl($client, ['scope' => 'read delete']), ['scopes' => ['read', 'delete']]);
    Event::assertDispatched(AiScopeElevated::class, fn (AiScopeElevated $event): bool => $event->added === ['delete']);
});

it('spends a code once and only as it was asked', function () {
    $desk = new Desk;
    [$client, $other] = [registered(), registered()];
    signIn($desk->ada);
    $code = fn (): string => answered(authorizeUrl($client, ['prompt' => 'x', 'scope' => 'read']), [])['code'];
    $spent = $code();
    exchange($client, $spent)->assertOk();
    exchange($client, $spent)->assertStatus(400)->assertJsonPath('error', 'invalid_grant');
    // The consent holds, so the page asks no more.
    $next = fn (): string => cameBack((string) get(authorizeUrl($client))->headers->get('Location'))['code'];
    exchange($other, $next())->assertJsonPath('error', 'invalid_grant');
    exchange($client, $next(), 'http://localhost/wire/anvil/api')->assertJsonPath('error', 'invalid_target');
    askToken(['grant_type' => 'authorization_code', 'client_id' => $client, 'code' => $next(), 'redirect_uri' => CALLBACK, 'code_verifier' => str_repeat('w', 43), 'resource' => FORGE_API])->assertJsonPath('error', 'invalid_grant');
    $late = $next();
    travel(6)->minutes();
    exchange($client, $late)->assertJsonPath('error', 'invalid_grant');
    expect(Token::query()->count())->toBe(1);
});

it('rotates a refresh token, and ends every token of a client that sends one again', function () {
    $desk = new Desk;
    $client = registered();
    $first = tokensFor($desk->ada, $client, 'read write');
    $refresh = fn (string $token, string $scope = ''): TestResponse => askToken(['grant_type' => 'refresh_token', 'client_id' => $client, 'refresh_token' => $token, 'scope' => $scope]);
    $refresh($first['refresh_token'], 'read delete')->assertJsonPath('error', 'invalid_scope');
    $second = $refresh($first['refresh_token'], 'read')->assertOk()->assertJsonPath('scope', 'read')->json();
    [$access, $next] = [data_get($second, 'access_token'), data_get($second, 'refresh_token')];
    assert(is_string($access) && is_string($next));
    WireTestCase::wire($first['access_token'], 'GET', '/wire/forge/api/articles')->assertUnauthorized();
    WireTestCase::wire($access, 'GET', '/wire/forge/api/articles')->assertOk();

    $refresh($first['refresh_token'])->assertJsonPath('error', 'invalid_grant');
    WireTestCase::wire($access, 'GET', '/wire/forge/api/articles')->assertUnauthorized();
    $refresh($next)->assertJsonPath('error', 'invalid_grant');
});

it('keeps no secret, and expires what a client holds', function () {
    $desk = new Desk;
    $tokens = tokensFor($desk->ada, registered());
    $row = Token::query()->firstOrFail();
    expect($row->token_hash)->toBe(hash('sha256', $tokens['access_token']))->and($row->toArray())->not->toHaveKeys(['token_hash', 'refresh_hash']);
    travel(61)->minutes();
    WireTestCase::wire($tokens['access_token'], 'GET', '/wire/forge/api/articles')->assertUnauthorized();
    travel(32)->days();
    Artisan::call('halogen:prune');
    expect(Token::query()->count())->toBe(0)->and(Code::query()->count())->toBe(0);
});

it('ends a client\'s own token and says nothing of others', function () {
    $desk = new Desk;
    [$client, $other] = [registered(), registered()];
    $token = tokensFor($desk->ada, $client)['access_token'];
    askToken(['client_id' => $other, 'token' => $token], 'revoke')->assertOk();
    WireTestCase::wire($token, 'GET', '/wire/forge/api/articles')->assertOk();
    askToken(['client_id' => $client, 'token' => $token], 'revoke')->assertOk();
    WireTestCase::wire($token, 'GET', '/wire/forge/api/articles')->assertUnauthorized();
});

it('sends nobody to a redirect URI that the client did not register', function () {
    $desk = new Desk;
    $client = registered();
    signIn($desk->ada);
    get(authorizeUrl($client, ['redirect_uri' => 'https://evil.example/callback']))->assertStatus(400)->assertHeaderMissing('Location');
    $refused = fn (string $name, string $value): string => cameBack((string) get(authorizeUrl($client, [$name => $value]))->assertStatus(303)->headers->get('Location'))['error'];
    expect($refused('code_challenge_method', 'plain'))->toBe('invalid_request')
        ->and($refused('scope', 'read admin'))->toBe('invalid_scope')
        ->and($refused('resource', 'https://evil.example/api'))->toBe('invalid_target')
        ->and($refused('response_type', 'token'))->toBe('unsupported_response_type');
});

it('asks another session, a stale page and a denial for nothing', function () {
    $desk = new Desk;
    $client = registered();
    signIn($desk->ada);
    $request = HalogenPage::from(get(authorizeUrl($client)))->props->request;
    $answer = ['request' => $request, 'allow' => false];
    signIn($desk->ada);
    postJson('/wire/oauth/authorize', $answer)->assertStatus(400);
    signIn(WireTestCase::editor('editor', $desk->forge));
    postJson('/wire/oauth/authorize', $answer)->assertStatus(400);
    signIn($desk->ada);
    $request = HalogenPage::from(get(authorizeUrl($client)))->props->request;
    $answer = ['request' => $request, 'allow' => false];
    // Allowing waits for the password, and denying doesn't.
    postJson('/wire/oauth/authorize', ['request' => $request, 'allow' => true, 'scopes' => ['read']])->assertStatus(423);
    expect(cameBack((string) postJson('/wire/oauth/authorize', $answer)->assertStatus(303)->headers->get('Location'))['error'])->toBe('access_denied');
    postJson('/wire/oauth/authorize', $answer)->assertStatus(400);
    // A forged answer gets no scope beyond the client's request.
    expect(answered(authorizeUrl($client), ['scopes' => ['write', 'delete']])['error'])->toBe('access_denied');
});

it('keeps a consent to the tenants that the user chose', function () {
    $desk = new Desk;
    $client = registered();
    signIn($desk->ada);
    $chosen = answered(authorizeUrl($client), ['tenants' => [(string) $desk->forge->id]]);
    exchange($client, $chosen['code'])->assertOk();
    $page = HalogenPage::from(get(authorizeUrl($client, ['resource' => 'http://localhost/wire/anvil/api']))->assertOk());
    expect(data_get($page->props, 'selectedTenants'))->toBe([(string) $desk->forge->id]);
    expect(answered(authorizeUrl($client, ['resource' => 'http://localhost/wire/anvil/api']), ['tenants' => [(string) $desk->forge->id]])['error'])->toBe('access_denied');
});

it('reads a client\'s metadata document from a public address alone', function () {
    $desk = new Desk;
    signIn($desk->ada);
    $url = 'https://app.example/client.json';
    $dns = Mockery::mock(Dns::class);
    $dns->allows('isPinned')->andReturnTrue();
    $dns->allows('addresses')->andReturnValues([['93.184.215.14', '10.0.0.1'], ['93.184.215.14']]);
    app()->instance(Dns::class, $dns);
    Http::preventStrayRequests();
    Http::fake([$url => Http::sequence()->push(['client_id' => 'https://other.example/client.json', 'redirect_uris' => [CALLBACK]])->push(['client_id' => $url, 'client_name' => 'App', 'logo_uri' => 'http://app.example/logo.png', 'redirect_uris' => [CALLBACK]])]);

    get(authorizeUrl($url))->assertStatus(400);
    Http::assertNothingSent();
    get(authorizeUrl($url))->assertStatus(400);
    $page = HalogenPage::from(get(authorizeUrl($url))->assertOk());
    expect(data_get($page->props, 'client.name'))->toBe('App')->and(data_get($page->props, 'client.host'))->toBe('app.example')->and(data_get($page->props, 'client.logoUri'))->toBeNull();
    get(authorizeUrl($url))->assertOk();
    Http::assertSentCount(2);
});

it('logs each token and client once, by its name and never by its secret', function () {
    $desk = new Desk;
    $client = registered();
    signIn($desk->ada);
    post('/wire/confirm-password', ['password' => 'secret-password']);
    $made = postJson('/wire/forge/access-tokens', ['name' => 'Script', 'scopes' => ['read'], 'resources' => ['articles'], 'expiresInDays' => 30])->assertOk();
    $id = AccessToken::query()->sole()->id;
    $connected = tokensFor($desk->ada, $client);
    askToken(['grant_type' => 'refresh_token', 'client_id' => $client, 'refresh_token' => $connected['refresh_token']])->assertOk();
    $row = Client::query()->where('client_id', $client)->firstOrFail();
    delete("/wire/forge/access-tokens/{$id}")->assertRedirect();
    delete("/wire/forge/access-tokens/{$id}")->assertNotFound();
    delete("/wire/forge/ai-clients/{$row->id}")->assertRedirect();
    delete("/wire/forge/ai-clients/{$row->id}")->assertNotFound();

    $entries = ActivityLogEntry::query()->whereIn('event', ['access_token_created', 'access_token_revoked', 'ai_client_authorized', 'ai_client_revoked', 'ai_scope_elevated'])->orderBy('id')->get();
    $details = fn (ActivityLogEntry $entry): array => array_column($entry->changes, 'new', 'field');
    expect($entries->map(fn (ActivityLogEntry $entry): array => [$entry->event, $entry->user_id, $details($entry)])->all())->toBe([
        ['access_token_created', (string) $desk->ada->id, ['token' => 'Script', 'scopes' => 'read:articles', 'ip' => '127.0.0.1']],
        ['ai_client_authorized', (string) $desk->ada->id, ['client' => $row->name, 'client_id' => $client, 'scopes' => $details($entries[1])['scopes'], 'ip' => '127.0.0.1']],
        ['access_token_revoked', (string) $desk->ada->id, ['token' => 'Script', 'ip' => '127.0.0.1']],
        ['ai_client_revoked', (string) $desk->ada->id, ['client' => $row->name, 'client_id' => $client, 'ip' => '127.0.0.1']],
    ]);
    $written = (string) json_encode(ActivityLogEntry::query()->get());
    $plain = $made->json('plainText');
    foreach ([is_string($plain) ? $plain : '', $connected['access_token'], $connected['refresh_token']] as $secret) {
        expect(strlen($secret))->toBeGreaterThan(20)->and($written)->not->toContain($secret);
    }
});

it('shows a user their tokens and clients, which they end', function () {
    Event::fake([AccessTokenCreated::class, AccessTokenRevoked::class, AiClientRevoked::class]);
    $desk = new Desk;
    $client = registered();
    $connected = tokensFor($desk->ada, $client);
    $token = app(AccessTokens::class)->create('wire', $desk->ada, 'Script', Grant::make(AiScope::Read)->only(['articles']))->token;
    $page = HalogenPage::from(get('/wire/forge/profile')->assertOk());
    $state = data_get($page->props, 'aiAccess');
    expect(data_get($state, 'isOwn'))->toBeTrue()
        ->and(data_get($state, 'tokens.0.grant.resources'))->toBe(['Articles'])
        ->and(data_get($state, 'clients.0.servers.0.label'))->toBe('HTTP API')
        ->and(data_get($state, 'newToken.defaultExpiresInDays'))->toBe(30)
        ->and(data_get($state, 'clientsUrl'))->toBe('http://localhost/wire/forge/ai-clients');

    $row = Client::query()->where('client_id', $client)->firstOrFail();
    signIn(WireTestCase::editor('editor', $desk->forge));
    delete("/wire/forge/ai-clients/{$row->id}")->assertNotFound();
    signIn($desk->ada);
    delete("/wire/forge/access-tokens/{$token->id}")->assertRedirect();
    delete("/wire/forge/ai-clients/{$row->id}")->assertRedirect();
    WireTestCase::wire($connected['access_token'], 'GET', '/wire/forge/api/articles')->assertUnauthorized();
    askToken(['grant_type' => 'refresh_token', 'client_id' => $client, 'refresh_token' => $connected['refresh_token']])->assertJsonPath('error', 'invalid_grant');
    $ada = (string) $desk->ada->id;
    Event::assertDispatched(AccessTokenCreated::class, fn (AccessTokenCreated $event): bool => $event->actor === $ada && $event->abilities === ['read:articles']);
    Event::assertDispatched(AccessTokenRevoked::class, fn (AccessTokenRevoked $event): bool => $event->actor === $ada && $event->token === $token->id);
    Event::assertDispatched(AiClientRevoked::class, fn (AiClientRevoked $event): bool => $event->user === $ada && $event->client === $client);
});

it('lets whom the policy names end another user\'s access', function () {
    $desk = new Desk;
    $client = registered();
    $connected = tokensFor($desk->ada, $client);
    $token = app(AccessTokens::class)->create('wire', $desk->ada, 'Script', Grant::make(AiScope::Read))->token;
    $row = Client::query()->where('client_id', $client)->firstOrFail();
    $staff = "/wire/forge/staff/{$desk->ada->id}";
    signIn(WireTestCase::editor('editor', $desk->forge));
    expect(HalogenPage::from(get($staff)->assertOk())->props->aiAccess)->toBeNull();
    delete("{$staff}/access-tokens/{$token->id}")->assertForbidden();
    delete("{$staff}/ai-clients/{$row->id}")->assertForbidden();

    signIn(WireTestCase::editor('chief', $desk->forge));
    $state = HalogenPage::from(get($staff)->assertOk())->props->aiAccess;
    expect(data_get($state, 'isOwn'))->toBeFalse()->and(data_get($state, 'newToken'))->toBeNull()->and(data_get($state, 'tokensUrl'))->toBe("http://localhost{$staff}/access-tokens");
    delete("{$staff}/access-tokens/{$token->id}")->assertRedirect();
    delete("{$staff}/access-tokens/{$token->id}")->assertNotFound();
    delete("{$staff}/ai-clients/{$row->id}")->assertRedirect();
    WireTestCase::wire($connected['access_token'], 'GET', '/wire/forge/api/articles')->assertUnauthorized();
});

it('answers at the application\'s own host, whichever the request names', function () {
    $desk = new Desk;
    $client = registered();
    $token = tokensFor($desk->ada, $client)['access_token'];
    $on = fn (string $method, string $path, array $server = []): TestResponse => call($method, "https://other.example{$path}", server: ['CONTENT_TYPE' => 'application/x-www-form-urlencoded', 'HTTP_ACCEPT' => 'application/json', ...$server]);

    get('/.well-known/oauth-authorization-server/wire')->assertOk()->assertJsonPath('issuer', 'http://localhost/wire');
    foreach (['/.well-known/oauth-authorization-server/wire', '/.well-known/oauth-protected-resource/wire/forge/api', '/.well-known/oauth-protected-resource/wire/mcp', authorizeUrl($client)] as $path) {
        $on('GET', $path)->assertStatus(421);
    }
    foreach (['/wire/oauth/token', '/wire/oauth/revoke', '/wire/oauth/register', '/wire/forge/mcp', '/wire/oauth/authorize'] as $path) {
        $on('POST', $path, ['HTTP_AUTHORIZATION' => "Bearer {$token}"])->assertStatus(421);
    }
    $on('GET', '/wire/forge/api/articles')->assertHeader('WWW-Authenticate', 'Bearer resource_metadata="http://localhost/.well-known/oauth-protected-resource/wire/forge/api", scope="read"');
});

it('names itself as a client\'s URL parser does, however the application\'s URL is written', function (string $written, string $address) {
    config(['app.url' => $written]);
    $desk = new Desk;
    $on = fn (string $method, string $path, array $form = [], array $server = []): TestResponse => call($method, "{$address}{$path}", content: http_build_query($form), server: ['CONTENT_TYPE' => 'application/x-www-form-urlencoded', 'HTTP_ACCEPT' => 'application/json', ...$server]);
    $on('GET', '/.well-known/oauth-authorization-server/wire')->assertOk()->assertJsonPath('issuer', "{$address}/wire")->assertJsonPath('token_endpoint', "{$address}/wire/oauth/token");
    $on('GET', '/.well-known/oauth-protected-resource/wire/forge/mcp')->assertOk()->assertJsonPath('resource', "{$address}/wire/forge/mcp");

    $client = postJson("{$address}/wire/oauth/register", ['client_name' => 'Claude', 'redirect_uris' => [CALLBACK]])->assertCreated()->json('client_id');
    assert(is_string($client));
    signIn($desk->ada);
    $page = HalogenPage::from(get($address.authorizeUrl($client, ['resource' => "{$address}/wire/forge/mcp"]))->assertOk());
    post("{$address}/wire/confirm-password", ['password' => 'secret-password'])->assertRedirect();
    $back = cameBack((string) postJson("{$address}/wire/oauth/authorize", ['request' => $page->props->request, 'allow' => true, 'scopes' => ['read']])->assertStatus(303)->headers->get('Location'));
    expect($back['iss'])->toBe("{$address}/wire");
    $grant = ['grant_type' => 'authorization_code', 'client_id' => $client, 'code' => $back['code'], 'redirect_uri' => CALLBACK, 'code_verifier' => str_repeat('v', 43)];
    $token = $on('POST', '/wire/oauth/token', [...$grant, 'resource' => "{$address}/wire/forge/mcp"])->assertOk()->json('access_token');
    assert(is_string($token));

    call('POST', "{$address}/wire/forge/mcp", server: ['CONTENT_TYPE' => 'application/json', 'HTTP_ACCEPT' => 'application/json', 'HTTP_AUTHORIZATION' => "Bearer {$token}"], content: '{"jsonrpc":"2.0","id":1,"method":"tools/list"}')
        ->assertOk()->assertJsonPath('result.tools.0.name', 'describe-resources');
    $on('GET', '/wire/anvil/api/articles', server: ['HTTP_AUTHORIZATION' => "Bearer {$token}"])->assertUnauthorized();
})->with([
    'a host in capitals' => ['https://Shop.Example.com', 'https://shop.example.com'],
    'a default port' => ['HTTPS://shop.example.com:443/', 'https://shop.example.com'],
]);

it('ends the tokens of a consent that loses a scope', function () {
    $desk = new Desk;
    $client = registered();
    signIn($desk->ada);
    $chosen = answered(authorizeUrl($client, ['scope' => 'read write']), ['scopes' => ['read', 'write'], 'tenants' => [(string) $desk->forge->id]]);
    /** @var array{access_token: string, refresh_token: string} $tokens */
    $tokens = exchange($client, $chosen['code'])->assertOk()->json();
    // The step-up asks for a scope more, and the user keeps the client to one, in each of their tenants.
    answered(authorizeUrl($client, ['scope' => 'read delete']), ['scopes' => ['read']]);

    WireTestCase::wire($tokens['access_token'], 'GET', '/wire/forge/api/articles')->assertUnauthorized();
    askToken(['grant_type' => 'refresh_token', 'client_id' => $client, 'refresh_token' => $tokens['refresh_token']])->assertJsonPath('error', 'invalid_grant');
});

it('gives no token beyond the consent as it is now', function () {
    $desk = new Desk;
    $client = registered();
    $tokens = tokensFor($desk->ada, $client, 'read write');
    Consent::query()->sole()->update(['abilities' => ['read']]);

    askToken(['grant_type' => 'refresh_token', 'client_id' => $client, 'refresh_token' => $tokens['refresh_token']])->assertJsonPath('error', 'invalid_grant');
    expect(Token::query()->whereNull('revoked_at')->count())->toBe(0);
});

it('ends what acts for a user in every panel, and nobody else\'s', function () {
    Event::fake([AccessTokenRevoked::class, AiClientRevoked::class]);
    $desk = new Desk;
    $client = registered();
    $tokens = tokensFor($desk->ada, $client);
    $code = cameBack((string) get(authorizeUrl($client))->headers->get('Location'))['code'];
    $access = app(AccessTokens::class);
    $create = fn (Editor $user, string $panel, string $name): AccessToken => $access->create($panel, $user, $name, Grant::make(AiScope::Read))->token;
    $wire = $create($desk->ada, 'wire', 'Wire');
    $feed = $create($desk->ada, 'feed', 'Feed');
    $expired = $create($desk->ada, 'wire', 'Expired');
    $expired->forceFill(['expires_at' => now()->subMinute()])->save();
    $colleague = $create(WireTestCase::editor(), 'wire', 'Colleague');
    // Another type's user with the same key.
    $reader = $create($desk->ada, 'wire', 'Reader');
    $reader->forceFill(['tokenable_type' => 'reader'])->save();

    expect(app(ActingPrograms::class)->end($desk->ada))->toBeTrue()
        ->and(AccessToken::query()->pluck('name')->sort()->values()->all())->toBe(['Colleague', 'Expired', 'Reader']);
    WireTestCase::wire($tokens['access_token'], 'GET', '/wire/forge/api/articles')->assertUnauthorized();
    askToken(['grant_type' => 'refresh_token', 'client_id' => $client, 'refresh_token' => $tokens['refresh_token']])->assertJsonPath('error', 'invalid_grant');
    exchange($client, $code)->assertJsonPath('error', 'invalid_grant');
    $id = (string) $desk->ada->id;
    Event::assertDispatchedTimes(AccessTokenRevoked::class, 2);
    foreach ([$wire, $feed] as $token) {
        Event::assertDispatched(AccessTokenRevoked::class, fn (AccessTokenRevoked $event): bool => $event->token === $token->id && $event->panel === $token->panel && $event->actor === $id && $event->user === $id);
    }
    Event::assertDispatchedTimes(AiClientRevoked::class, 1);
    Event::assertDispatched(AiClientRevoked::class, fn (AiClientRevoked $event): bool => $event->client === $client && $event->panel === 'wire' && $event->actor === $id);
    expect(app(ActingPrograms::class)->end($desk->ada))->toBeFalse();
});

it('shows where the user goes back to', function () {
    $desk = new Desk;
    $id = postJson('/wire/oauth/register', ['client_name' => 'Claude', 'redirect_uris' => ['https://claude.ai/callback', 'https://second.example/callback']])->assertCreated()->json('client_id');
    assert(is_string($id));
    signIn($desk->ada);
    $page = HalogenPage::from(get(authorizeUrl($id, ['redirect_uri' => 'https://second.example/callback']))->assertOk());

    expect(data_get($page->props, 'client.host'))->toBe('second.example')
        ->and(Client::query()->sole()->host())->toBe('claude.ai, second.example');
});

it('sends an app on the user\'s machine back to whichever port it listens on', function () {
    $desk = new Desk;
    $id = postJson('/wire/oauth/register', ['redirect_uris' => ['http://127.0.0.1/callback', 'https://app.example/callback']])->assertCreated()->json('client_id');
    assert(is_string($id));
    signIn($desk->ada);
    get(authorizeUrl($id, ['redirect_uri' => 'http://127.0.0.1:51234/callback']))->assertOk();
    foreach (['http://127.0.0.1:51234/other', 'http://127.0.0.1:51234@evil.example/callback', 'http://127.0.0.1.evil.example/callback', 'http://localhost:51234/callback', 'https://app.example:8443/callback'] as $uri) {
        get(authorizeUrl($id, ['redirect_uri' => $uri]))->assertStatus(400);
    }
});

it('logs why a document could not be reached, and tells the user without it', function () {
    $desk = new Desk;
    signIn($desk->ada);
    $dns = Mockery::mock(Dns::class);
    $dns->allows('isPinned')->andReturnTrue();
    $dns->allows('addresses')->andReturn(['93.184.215.14']);
    app()->instance(Dns::class, $dns);
    Http::fake(['https://app.example/*' => Http::failedConnection('Connection refused by 93.184.215.14')]);
    Exceptions::fake();

    $page = get(authorizeUrl('https://app.example/client.json'))->assertStatus(503)->assertDontSee('Connection refused');
    expect(data_get(HalogenPage::from($page)->props, 'description'))->toBe("The panel couldn't read the app's details at app.example. Try again in a few minutes.");
    Exceptions::assertReported(fn (FetchUnavailable $error): bool => $error->getPrevious()?->getMessage() === 'Connection refused by 93.184.215.14');
});

it('reads a document at a plain host name alone', function (string $url) {
    $desk = new Desk;
    signIn($desk->ada);
    $dns = Mockery::mock(Dns::class);
    $dns->allows('isPinned')->andReturnTrue();
    $dns->allows('addresses')->andReturn(['93.184.215.14']);
    app()->instance(Dns::class, $dns);
    Http::preventStrayRequests();
    Http::fake();

    get(authorizeUrl($url))->assertStatus(400);
    expect(fn () => app(PublicFetch::class)->json($url, 100))->toThrow(FetchRefused::class);
    Http::assertNothingSent();
})->with(['https://a%2eb.example/client.json', 'https://bücher.example/client.json', 'https://app.example./client.json', 'https://0x7f.1/client.json', 'https://2130706433/client.json', 'https://a_b.example/client.json']);

it('reads no document without curl', function () {
    $dns = Mockery::mock(Dns::class);
    $dns->allows('isPinned')->andReturnFalse();
    $dns->allows('addresses')->andReturn(['93.184.215.14']);
    app()->instance(Dns::class, $dns);
    Http::fake();

    expect(fn () => app(PublicFetch::class)->json('https://app.example/client.json', 100))->toThrow(RuntimeException::class, 'ext-curl');
    Http::assertNothingSent();
});

it('counts the refreshes of a user\'s own tokens alone', function () {
    $desk = new Desk;
    $client = registered();
    $tokens = tokensFor($desk->ada, $client);
    $refresh = fn (string $token, string $address): TestResponse => call('POST', '/wire/oauth/token', server: ['CONTENT_TYPE' => 'application/x-www-form-urlencoded', 'REMOTE_ADDR' => $address],
        content: http_build_query(['grant_type' => 'refresh_token', 'client_id' => $client, 'refresh_token' => $token]));
    for ($at = 0; $at < 60; $at++) {
        $refresh('unknown', '198.51.100.7')->assertStatus(400);
    }
    $refresh('unknown', '198.51.100.7')->assertStatus(429);

    $refresh($tokens['refresh_token'], '198.51.100.8')->assertOk();
});

it('ends what a code gave once it comes again', function () {
    $desk = new Desk;
    $client = registered();
    signIn($desk->ada);
    $code = answered(authorizeUrl($client), [])['code'];
    /** @var array{access_token: string, refresh_token: string} $first */
    $first = exchange($client, $code)->assertOk()->json();
    $other = tokensFor($desk->ada, registered())['access_token'];
    /** @var array{access_token: string} $second */
    $second = askToken(['grant_type' => 'refresh_token', 'client_id' => $client, 'refresh_token' => $first['refresh_token']])->assertOk()->json();
    exchange($client, $code)->assertJsonPath('error', 'invalid_grant');

    WireTestCase::wire($second['access_token'], 'GET', '/wire/forge/api/articles')->assertUnauthorized();
    WireTestCase::wire($other, 'GET', '/wire/forge/api/articles')->assertOk();
});
