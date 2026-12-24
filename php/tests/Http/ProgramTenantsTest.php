<?php

declare(strict_types=1);

use Halogen\Accounts\MultiFactor\RelyingParty;
use Halogen\Ai\AccessToken;
use Halogen\Ai\AiAccess;
use Halogen\Ai\Grant;
use Halogen\Ai\OAuthServer;
use Halogen\Api\Api;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Mcp\Mcp;
use Halogen\Navigation\MenuItem;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Panels;
use Halogen\Schema\AiScope;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Testing\FakeAuthenticator;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Dashboards\ClearReports;
use Halogen\Tests\Fixtures\Newsroom\IssueResource;
use Halogen\Tests\Fixtures\Newsroom\Paywall;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\Series;
use Halogen\Tests\Fixtures\Newsroom\StaffResource;
use Halogen\Tests\Fixtures\Newsroom\Tag;
use Halogen\Tests\Fixtures\Newsroom\TagResource;
use Halogen\Tests\Fixtures\Newsroom\VenueResource;
use Halogen\Tests\Fixtures\Wire\Desk;
use Halogen\Tests\Fixtures\Wire\WiredArticleResource;
use Halogen\Tests\Fixtures\Wire\WiredProfile;
use Halogen\Tests\Fixtures\Wire\WiredSeriesResource;
use Halogen\Tests\WireTestCase;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Routing\RouteCollection;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Route;
use Inertia\Testing\AssertableInertia;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\delete;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

uses(WireTestCase::class);

/** @param (Closure(Panel): mixed)|null $set What the panel has beside its programs and its tenants. */
function pressPanel(?Closure $set = null): void
{
    app()->register(new class(app(), $set ?? fn () => null) extends PanelProvider
    {
        /** @param Closure(Panel): mixed $set */
        public function __construct(Application $app, private readonly Closure $set)
        {
            parent::__construct($app);
        }

        public function panel(): Panel
        {
            $panel = Panel::make('press')->path('press')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)
                ->profile(WiredProfile::class)->accessTokens()->oauth(OAuthServer::make()->dynamicClientRegistration())
                ->api(Api::make()->search()->action(ClearReports::class))->mcp(Mcp::make()->action(ClearReports::class))
                ->userMenuItems([MenuItem::action(ClearReports::class)])->databaseNotifications()
                ->resources([VenueResource::class, WiredArticleResource::class, IssueResource::class, WiredSeriesResource::class, TagResource::class, StaffResource::class]);
            ($this->set)($panel);

            return $panel;
        }
    });
    Route::getRoutes()->refreshNameLookups();
}

/** Opens issues and tags to programs, and asks a tenant to pay for them. */
function paidIssuesAndTags(): void
{
    app()->bind(IssueResource::class, fn () => new class extends IssueResource
    {
        public function requiresTenantSubscription(): bool
        {
            return true;
        }

        public function api(Columns $issue): ApiAccess
        {
            return ApiAccess::read()->create()->update()->delete();
        }

        public function ai(Columns $issue): AiAccess
        {
            return AiAccess::read()->create()->update()->delete();
        }
    });
    app()->bind(TagResource::class, fn () => new class extends TagResource
    {
        public function requiresTenantSubscription(): bool
        {
            return true;
        }
    });
}

it('asks a tenant to pay before a program works in it', function () {
    pressPanel(fn (Panel $panel) => $panel->tenantBillingProvider(Paywall::class)->requiresTenantSubscription());
    $desk = new Desk;
    $desk->ada->update(['role' => 'admin']);
    $token = WireTestCase::token($desk->ada, 'press');
    $path = '/press/anvil/api';

    WireTestCase::wire($token, 'GET', '/press/forge/api/articles')->assertOk();
    foreach ([
        ['GET', 'articles'], ['POST', 'articles'], ['GET', "articles/{$desk->foreign->id}"], ['PATCH', "articles/{$desk->foreign->id}"], ['DELETE', "articles/{$desk->foreign->id}"],
        ['POST', 'articles/actions/move'], ['POST', 'articles/actions/move-selected'], ['POST', 'actions/clear-reports'],
    ] as [$method, $at]) {
        WireTestCase::wire($token, $method, "{$path}/{$at}", ['title' => 'Free', 'selection' => ['keys' => [(string) $desk->foreign->id]]], ['If-Match' => '*'])
            ->assertStatus(402)->assertHeader('Content-Type', 'application/problem+json')->assertJsonPath('status', 402);
    }
    expect($desk->foreign->refresh()->title)->toBe('Lending');
    WireTestCase::wire($token, 'GET', "{$path}/search?search=Lending")->assertOk()->assertExactJson([]);
    WireTestCase::wire($token, 'GET', '/press/forge/api/search?search=Borrowing')->assertOk()->assertJsonCount(1);

    // What the token doesn't grant and what the API doesn't open come first.
    $reader = WireTestCase::token($desk->ada, 'press', Grant::make(AiScope::Read));
    WireTestCase::wire($reader, 'POST', "{$path}/articles")->assertForbidden();
    WireTestCase::wire($token, 'GET', "{$path}/staff")->assertNotFound();
});

it('asks a tenant to pay for the resources that say so, and for what it links of them', function () {
    paidIssuesAndTags();
    pressPanel(fn (Panel $panel) => $panel->tenantBillingProvider(Paywall::class));
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada, 'press');
    $series = fn (Publication $of): Series => Series::query()->create(['publication_id' => $of->id, 'title' => 'Rust', 'beat' => 'local']);
    $tag = fn (Publication $of): Tag => Tag::query()->forceCreate(['publication_id' => $of->id, 'name' => 'systems']);
    $link = fn (Publication $in, string $method) => WireTestCase::wire($token, $method, "/press/{$in->slug}/api/series/{$series($in)->id}/relationships/tags", ['keys' => [(string) $tag($in)->id], 'input' => ['source' => 'script']]);

    WireTestCase::wire($token, 'GET', '/press/anvil/api/articles')->assertOk();
    WireTestCase::wire($token, 'GET', '/press/anvil/api/issues')->assertStatus(402);
    WireTestCase::wire($token, 'GET', "/press/anvil/api/issues/{$desk->other->id}")->assertStatus(402);
    WireTestCase::wire($token, 'GET', "/press/forge/api/issues/{$desk->issue->id}")->assertOk();
    $link($desk->forge, 'POST')->assertNoContent();
    $link($desk->anvil, 'POST')->assertStatus(402);
    $link($desk->anvil, 'DELETE')->assertStatus(402);
    WireTestCase::wire($token, 'GET', '/press/anvil/api/search?search=July')->assertOk()->assertExactJson([]);

    $names = fn (string $tenant): mixed => tool($token, 'describe-resources', path: "/press/{$tenant}/mcp")->json('result.structuredContent.resources.*.resource');
    expect($names('forge'))->toContain('issues')->and($names('anvil'))->not->toContain('issues')->toContain('articles', 'series');
    $relations = fn (string $tenant): mixed => tool($token, 'describe-resources', ['resource' => 'series'], path: "/press/{$tenant}/mcp")->json('result.structuredContent.resources.0.relationships') ?? [];
    expect($relations('forge'))->toHaveCount(1)->and($relations('anvil'))->toBe([]);
    $enum = fn (string $tenant): mixed => mcp($token, 'tools/list', path: "/press/{$tenant}/mcp")->json('result.tools.1.inputSchema.properties.resource.enum');
    expect($enum('forge'))->toContain('issues')->and($enum('anvil'))->not->toContain('issues');
    $linked = tool($token, 'attach-records', ['resource' => 'series', 'key' => (string) $series($desk->anvil)->id, 'relationship' => 'tags', 'keys' => [(string) $tag($desk->anvil)->id], 'input' => ['source' => 'script']], path: '/press/anvil/mcp');
    expect($linked->json('result.isError') ?? $linked->json('error.code'))->toBeTruthy();
    foreach (['list-records' => [], 'get-record' => ['key' => (string) $desk->other->id], 'describe-resources' => []] as $name => $arguments) {
        tool($token, $name, ['resource' => 'issues', ...$arguments], path: '/press/anvil/mcp')
            ->assertJsonPath('result.isError', true)->assertJsonPath('result.structuredContent.error', 'subscription_required');
    }
    $get = tool($token, 'get-record', ['resource' => 'articles', 'key' => (string) $desk->foreign->id], path: '/press/anvil/mcp')->assertJsonPath('result.structuredContent.title', 'Lending');
    expect($get->json('result.structuredContent.related.*.resource'))->not->toContain('issues');
});

it('offers no tool of what the tenant has yet to pay for', function () {
    pressPanel(fn (Panel $panel) => $panel->tenantBillingProvider(Paywall::class)->requiresTenantSubscription());
    $desk = new Desk;
    $desk->ada->update(['role' => 'admin']);
    $token = WireTestCase::token($desk->ada, 'press');
    $tools = fn (string $tenant): mixed => mcp($token, 'tools/list', path: "/press/{$tenant}/mcp")->assertOk()->json('result.tools.*.name');

    expect($tools('forge'))->toContain('list-records', 'create-record', 'run-action')
        ->and($tools('anvil'))->not->toContain('list-records', 'create-record', 'run-action');
    tool($token, 'run-panel-action', ['action' => 'clear-reports'], path: '/press/anvil/mcp')->assertJsonMissingPath('result.structuredContent.message');
    tool($token, 'describe-resources', path: '/press/anvil/mcp')->assertJsonPath('result.structuredContent.resources', [])->assertJsonPath('result.structuredContent.panelActions', []);
    tool($token, 'list-records', ['resource' => 'articles'], path: '/press/anvil/mcp')->assertJsonPath('result.structuredContent.error', 'subscription_required');
});

it('says in the document which operations a subscription covers', function () {
    paidIssuesAndTags();
    pressPanel(fn (Panel $panel) => $panel->tenantBillingProvider(Paywall::class));
    $answers = fn (string $path, string $method): array => membersOf(openApi('press'), 'paths', $path, $method, 'responses');

    expect($answers('/issues', 'get'))->toContain('402')
        ->and($answers('/issues/{key}', 'patch'))->toContain('402')
        ->and($answers('/series/{key}/relationships/tags', 'post'))->toContain('402')
        ->and($answers('/articles', 'get'))->not->toContain('402')
        ->and($answers('/articles/actions/move', 'post'))->not->toContain('402')
        ->and($answers('/actions/clear-reports', 'post'))->not->toContain('402');
});

it('says so of the whole panel, whose document names no tenant', function () {
    pressPanel(fn (Panel $panel) => $panel->tenantBillingProvider(Paywall::class)->requiresTenantSubscription());
    $document = openApi('press');

    foreach (['/articles' => 'get', '/articles/actions/move' => 'post', '/actions/clear-reports' => 'post', '/series/{key}/relationships/tags' => 'delete'] as $path => $method) {
        expect(membersOf($document, 'paths', $path, $method, 'responses'))->toContain('402');
    }
    expect(membersOf($document, 'paths', '/search', 'get', 'responses'))->not->toContain('402');
});

it("serves programs on a tenant's own host", function () {
    pressPanel(fn (Panel $panel) => $panel->tenantDomain('{tenant}.press.test')->domain('press.test'));
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada, 'press', Grant::make(...AiScope::cases())->onlyTenants([$desk->forge]));
    [$api, $mcp] = ['http://forge.press.test/press/api', 'http://forge.press.test/press/mcp'];

    WireTestCase::wire($token, 'GET', "{$api}/articles")->assertOk()->assertJsonPath('data.*.title', ['Borrowing']);
    WireTestCase::wire($token, 'GET', "{$api}/articles/{$desk->foreign->id}")->assertNotFound();
    WireTestCase::wire($token, 'GET', 'http://anvil.press.test/press/api/articles')->assertNotFound();
    WireTestCase::wire($token, 'GET', 'http://press.test/press/forge/api/articles')->assertNotFound();
    WireTestCase::wire($token, 'GET', 'http://forge.evil.test/press/api/articles')->assertNotFound();
    mcp($token, 'tools/list', path: $mcp)->assertOk();
    mcp($token, 'tools/list', path: 'http://anvil.press.test/press/mcp')->assertNotFound();
    $created = WireTestCase::wire($token, 'POST', "{$api}/articles", ['title' => 'Lifetimes', 'issue_id' => $desk->issue->id, 'author_id' => $desk->ada->id])->assertCreated();
    expect($created->headers->get('Location'))->toStartWith("{$api}/articles/");

    getJson("{$api}/articles")->assertUnauthorized()->assertHeader('WWW-Authenticate', 'Bearer resource_metadata="http://forge.press.test/.well-known/oauth-protected-resource/press/api", scope="read"');
    getJson('http://forge.press.test/.well-known/oauth-protected-resource/press/api')->assertOk()
        ->assertJsonPath('resource', $api)->assertJsonPath('authorization_servers', ['http://press.test/press']);
    getJson('http://forge.press.test/.well-known/oauth-protected-resource/press/mcp')->assertOk()->assertJsonPath('resource', $mcp);
    getJson('http://press.test/.well-known/oauth-protected-resource/press/mcp')->assertOk()->assertJsonPath('resource', 'http://press.test/press/mcp');
    getJson('http://press.test/.well-known/oauth-authorization-server/press')->assertOk()->assertJsonPath('issuer', 'http://press.test/press');
    expect(partOf(openApi('press'), 'servers', 0, 'url'))->toBe('http://{tenant}.press.test/press/api');
});

it('offers the user the hosts of their tenants', function () {
    pressPanel(fn (Panel $panel) => $panel->tenantDomain('{tenant}.press.test')->domain('press.test'));
    $desk = new Desk;
    $audio = Publication::query()->forceCreate(['name' => 'Audio', 'slug' => 'Audio']);
    $desk->ada->publications()->attach($audio);
    actingAs($desk->ada);

    $page = get('http://forge.press.test/press/profile')->assertOk()->getContent();
    expect(stripslashes(html_entity_decode((string) $page)))->toContain('"mcpUrl":"http://forge.press.test/press/mcp"', '"tokensUrl":"http://forge.press.test/press/access-tokens"', '"clientsUrl":"http://forge.press.test/press/ai-clients"');
    $client = postJson('http://press.test/press/oauth/register', ['client_name' => 'Claude', 'redirect_uris' => [CALLBACK]])->assertCreated()->json('client_id');
    $ask = fn (string $resource) => get('http://press.test'.str_replace('/wire/', '/press/', authorizeUrl(is_string($client) ? $client : '', ['resource' => $resource])));
    $ask('http://forge.press.test/press/api')->assertOk()->assertInertia(fn (AssertableInertia $page) => $page->where('server.label', 'HTTP API of Forge'));
    expect((string) $ask('http://Audio.press.test/press/api')->headers->get('Location'))->toContain('error=invalid_target');
    expect((string) $ask('http://press.test/press/forge/api')->headers->get('Location'))->toContain('error=invalid_target');
});

it("names a program's tenant by the prefix and the column that the panel chooses", function () {
    pressPanel(fn (Panel $panel) => $panel->tenant(Publication::class, slugAttribute: fn (Columns $publications) => $publications->id)->tenantRoutePrefix('paper'));
    $desk = new Desk;
    $path = "/press/paper/{$desk->forge->id}";
    $token = WireTestCase::token($desk->ada, 'press', Grant::make(...AiScope::cases())->onlyTenants([$desk->forge]));

    WireTestCase::wire($token, 'GET', "{$path}/api/articles")->assertOk();
    WireTestCase::wire($token, 'GET', "/press/paper/{$desk->anvil->id}/api/articles")->assertNotFound();
    WireTestCase::wire($token, 'GET', '/press/paper/forge/api/articles')->assertNotFound();
    mcp($token, 'tools/list', path: "{$path}/mcp")->assertOk();
    getJson("/.well-known/oauth-protected-resource{$path}/mcp")->assertOk()->assertJsonPath('resource', "http://localhost{$path}/mcp");
    expect(partOf(openApi('press'), 'servers', 0, 'url'))->toBe('http://localhost/press/paper/{tenant}/api');
    actingAs($desk->ada);
    $page = get("{$path}/profile")->assertOk()->getContent();
    expect(stripslashes(html_entity_decode((string) $page)))->toContain("\"mcpUrl\":\"http://localhost{$path}/mcp\"");
});

it('ends what a token reaches in a tenant that its user left', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada, grant: Grant::make(AiScope::Read)->onlyTenants([$desk->forge]));
    WireTestCase::wire($token, 'GET', '/wire/forge/api/articles')->assertOk();
    $desk->ada->publications()->detach($desk->forge);

    WireTestCase::wire($token, 'GET', '/wire/forge/api/articles')->assertNotFound();
    mcp($token, 'tools/list')->assertNotFound();
    WireTestCase::wire($token, 'GET', '/wire/anvil/api/articles')->assertNotFound();
});

it('keeps the tokens and the consent of a user before the tenant pays', function () {
    pressPanel(fn (Panel $panel) => $panel->tenantBillingProvider(Paywall::class)->requiresTenantSubscription());
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada, 'press');
    actingAs($desk->ada);

    get('/press/anvil/profile')->assertOk();
    get('/press/anvil/issues')->assertRedirect('/press/anvil/billing');
    post('/press/confirm-password', ['password' => 'secret-password'])->assertRedirect();
    postJson('/press/anvil/access-tokens', ['name' => 'Script', 'scopes' => ['read'], 'expiresInDays' => 30])->assertOk()->assertJsonPath('token.name', 'Script');
    expect(AccessToken::query()->count())->toBe(2);
    $kept = AccessToken::query()->where('name', 'A script')->sole();
    delete("/press/anvil/access-tokens/{$kept->id}")->assertRedirect();
    expect(AccessToken::query()->where('name', 'A script')->exists())->toBeFalse();
    WireTestCase::wire($token, 'GET', '/press/forge/api/articles')->assertUnauthorized();

    $client = postJson('/press/oauth/register', ['client_name' => 'Claude', 'redirect_uris' => [CALLBACK]])->assertCreated()->json('client_id');
    get(str_replace('/wire/', '/press/', authorizeUrl(is_string($client) ? $client : '', ['resource' => 'http://localhost/press/anvil/api'])))->assertOk();
});

it("caches a panel's programs beside its tenants' hosts", function () {
    // The other panels of these tests are incomplete, which the command refuses.
    app()->forgetInstance(Panels::class);
    pressPanel(fn (Panel $panel) => $panel->tenantDomain('{tenant}.press.test')->domain('press.test')->tenantBillingProvider(Paywall::class)->requiresTenantSubscription());

    expect(Artisan::call('halogen:cache'))->toBe(0);
    $routes = Route::getRoutes();
    assert($routes instanceof RouteCollection);
    foreach ($routes->getRoutes() as $route) {
        $route->prepareForSerialization();
    }
    Route::setCompiledRoutes($routes->compile());
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada, 'press');
    WireTestCase::wire($token, 'GET', 'http://forge.press.test/press/api/articles')->assertOk();
    WireTestCase::wire($token, 'GET', 'http://anvil.press.test/press/api/articles')->assertStatus(402);
    mcp($token, 'tools/list', path: 'http://forge.press.test/press/mcp')->assertOk();
    getJson('http://forge.press.test/.well-known/oauth-protected-resource/press/mcp')->assertOk()->assertJsonPath('resource', 'http://forge.press.test/press/mcp');
    Artisan::call('halogen:clear');
});

it('confirms a password on the host of the page that asks', function () {
    pressPanel(fn (Panel $panel) => $panel->tenantDomain('{tenant}.press.test')->domain('press.test'));
    $desk = new Desk;
    actingAs($desk->ada);
    $home = 'http://forge.press.test/press';
    $asks = fn () => from("{$home}/profile")->post("{$home}/access-tokens", ['name' => 'Script', 'scopes' => ['read'], 'expiresInDays' => 30], ['X-Inertia' => 'true', 'X-Inertia-Version' => version('press')]);

    expect(stripslashes(html_entity_decode((string) get("{$home}/profile")->getContent())))->toContain("\"confirmUrl\":\"{$home}/confirm-password\"");
    $asks()->assertStatus(303)->assertRedirect("{$home}/confirm-password");
    $page = get("{$home}/confirm-password")->assertOk();
    expect($page->inertiaProps('url'))->toBe("{$home}/confirm-password")->and($page->inertiaProps('cancelUrl'))->toBe("{$home}/profile?new_token=1");
    postJson("{$home}/confirm-password", ['password' => 'wrong'])->assertJsonValidationErrors(['password']);
    post("{$home}/confirm-password", ['password' => 'secret-password'])->assertRedirect("{$home}/profile?new_token=1");
    $asks()->assertOk();

    get('http://press.test/press/confirm-password')->assertOk()->assertInertia(fn (AssertableInertia $page) => $page->where('url', 'http://press.test/press/confirm-password'));
    $desk->ada->publications()->detach($desk->forge);
    get("{$home}/confirm-password")->assertNotFound();
});

it("takes a passkey from the panel's host and the tenant's alone", function () {
    config(['app.url' => 'https://press.test']);
    pressPanel(fn (Panel $panel) => $panel->tenantDomain('{tenant}.press.test'));
    $desk = new Desk;
    app(CurrentTenant::class)->set($desk->forge);
    $party = new RelyingParty(app(Panels::class)->get('press'), app(CurrentTenant::class));
    $registers = function (string $origin) use ($party): bool {
        $laptop = new FakeAuthenticator;
        $laptop->origin = $origin;
        $options = $party->creation(random_bytes(32), 'ada', 'ada@example.com', []);
        $credential = $party->read($laptop->create(json_encode(['publicKey' => $party->toBrowser($options)], JSON_THROW_ON_ERROR)));

        return $credential !== null && $party->registered($credential, $options) !== null;
    };

    expect(array_map($registers, ['https://press.test', 'https://forge.press.test', 'https://anvil.press.test', 'https://evil.test']))->toBe([true, true, false, false]);
});
