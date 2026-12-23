<?php

declare(strict_types=1);

use Halogen\Accounts\MultiFactorAuthentication;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\InvalidDeclarations;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelResources;
use Halogen\Schema\AiScope;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Vault\Keeper;
use Halogen\Tests\Fixtures\Vault\LearnRiddle;
use Halogen\Tests\Fixtures\Vault\Riddle;
use Halogen\Tests\VaultTestCase;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\postJson;

uses(VaultTestCase::class);

/** @return TestResponse<Response> */
function asksForToken(): TestResponse
{
    return postJson('/vault/access-tokens', ['name' => 'Report', 'scopes' => ['read'], 'expiresInDays' => 30]);
}

function consentUrl(): string
{
    $client = postJson('/vault/oauth/register', ['client_name' => 'Claude', 'redirect_uris' => ['https://claude.ai/callback']])->assertCreated()->json('client_id');

    return '/vault/oauth/authorize?'.http_build_query([
        'response_type' => 'code', 'client_id' => $client, 'redirect_uri' => 'https://claude.ai/callback', 'scope' => 'read', 'state' => 'xyz',
        'code_challenge' => 'E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM', 'code_challenge_method' => 'S256', 'resource' => 'http://localhost/vault/mcp',
    ]);
}

it('gives no program access before the second factor passed', function () {
    $ada = keeper();
    $url = consentUrl();
    $token = app(AccessTokens::class)->create('vault', $ada, 'Report', Grant::make(AiScope::Read))->token;
    actingAs($ada);
    asksForToken()->assertUnauthorized();
    postJson('/vault/oauth/authorize', ['request' => 'any', 'allow' => true])->assertUnauthorized();
    $location = (string) get($url)->assertRedirect()->headers->get('Location');
    expect($location)->not->toContain('claude.ai');
    get('/vault/profile')->assertRedirect();
    Pest\Laravel\deleteJson("/vault/access-tokens/{$token->id}")->assertUnauthorized();
    expect($token->fresh())->not->toBeNull();

    actsAs($ada);
    asksForToken()->assertStatus(423);
    $request = get($url)->assertOk()->inertiaProps('request');
    postJson('/vault/oauth/authorize', ['request' => $request, 'allow' => true, 'scopes' => ['read']])->assertStatus(423);
    confirmed($ada);
    asksForToken()->assertOk();
});

it('gives no program access while the user must set up a second factor', function () {
    $admin = Keeper::join('head@example.com', ['role' => 'admin']);
    $url = consentUrl();
    confirmed($admin);

    asksForToken()->assertForbidden();
    get($url)->assertRedirect('/vault/multi-factor-authentication/set-up');
    postJson('/vault/oauth/authorize', ['request' => 'any', 'allow' => true])->assertForbidden();
    get('/vault/profile')->assertRedirect('/vault/multi-factor-authentication/set-up');
});

it('serves the token of a user who must set up a second factor, and one whose password changed', function () {
    $admin = Keeper::join('head@example.com');
    $token = app(AccessTokens::class)->create('vault', $admin, 'Report', Grant::make(AiScope::Read))->plainText;
    $call = fn (): TestResponse => postJson('/vault/mcp', ['jsonrpc' => '2.0', 'id' => 1, 'method' => 'tools/list', 'params' => ['_meta' => ['io.modelcontextprotocol/protocolVersion' => '2026-07-28', 'io.modelcontextprotocol/clientCapabilities' => (object) []]]],
        ['Authorization' => "Bearer {$token}", 'Mcp-Protocol-Version' => '2026-07-28', 'Mcp-Method' => 'tools/list']);
    $call()->assertOk();
    $admin->forceFill(['role' => 'admin', 'password' => 'another-password'])->save();
    $call()->assertOk();
    $admin->forceFill(['role' => 'barred'])->save();
    $call()->assertUnauthorized();
});

it("opens no action of a second factor's provider to programs", function () {
    $panel = Panel::make('safe')->renderer(PlainRenderer::class)->accessFor('open-vault')->accessTokens()->mcp(Mcp::make()->action(LearnRiddle::class))
        ->multiFactorAuthentication(MultiFactorAuthentication::make()->provider(Riddle::class))->definition();

    expect(fn () => PanelResources::build($panel, app()))->toThrow(InvalidDeclarations::class, 'LearnRiddle is on no page of the panel');
});
