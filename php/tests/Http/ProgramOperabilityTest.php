<?php

declare(strict_types=1);

use Halogen\Doctor\Checkup;
use Halogen\Tests\MigratedTables;
use Halogen\Tests\WireTestCase;
use Illuminate\Routing\RouteCollection;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Log;
use Illuminate\Support\Facades\Route;
use Illuminate\Support\Facades\Schema;
use Laravel\Mcp\Facades\Mcp;

use function Pest\Laravel\get;
use function Pest\Laravel\travel;

uses(WireTestCase::class);

afterEach(fn () => MigratedTables::$paths = []);

/** @return list<string> What the doctor finds on the panel itself. */
function findingsOf(string $panel): array
{
    $report = array_find(app(Checkup::class)->reports()['panels'], fn (array $report): bool => $report['id'] === $panel);

    return array_map(fn ($finding): string => $finding->text, $report['findings'] ?? []);
}

it('is ready without a page once the tokens have their table', function () {
    get('/feed/ready')->assertNoContent();
    $before = findingsOf('feed');

    Schema::drop('halogen_access_tokens');
    expect(array_values(array_diff(findingsOf('feed'), $before)))->toBe(['The database has no table [halogen_access_tokens]: run `php artisan halogen:install feed --ai`, then `php artisan migrate`.']);
    travel(11)->seconds();
    get('/feed/ready')->assertStatus(503);
});

it('answers every probe with one check in ten seconds', function () {
    $queries = 0;
    DB::listen(function () use (&$queries): void {
        $queries++;
    });
    get('/feed/ready')->assertNoContent();
    $once = $queries;
    foreach (range(1, 9) as $probe) {
        get('/feed/ready')->assertNoContent();
    }
    expect($once)->toBeGreaterThan(0)->and($queries)->toBe($once);

    Schema::drop('halogen_access_tokens');
    get('/feed/ready')->assertNoContent();
    travel(11)->seconds();
    get('/feed/ready')->assertStatus(503);
});

it('logs once why a server is not ready', function () {
    $log = Log::spy();
    get('/feed/ready')->assertNoContent();
    $log->shouldNotHaveReceived('warning');

    Schema::drop('halogen_access_tokens');
    foreach (range(1, 3) as $check) {
        travel(11)->seconds();
        get('/feed/ready')->assertStatus(503)->assertContent('');
    }
    $log->shouldHaveReceived('warning')->once()->withArgs(fn (string $told): bool => str_starts_with($told, "The [feed] panel isn't ready: The database has no table [halogen_access_tokens]"));
});

it('checks by itself while the server keeps no file', function () {
    config(['cache.stores.file' => ['driver' => 'missing']]);

    get('/feed/ready')->assertNoContent();
    Schema::drop('halogen_access_tokens');
    get('/feed/ready')->assertStatus(503);
});

it('is not ready where the check fails', function () {
    DB::listen(fn () => throw new RuntimeException('The database is down.'));
    get('/feed/ready')->assertStatus(503);
});

it('names the settings that break a panel in production', function () {
    config(['app.debug' => true, 'cache.default' => 'array']);
    expect(implode(' ', findingsOf('wire')))->not->toContain('APP_DEBUG', 'keeps nothing');
    app()->detectEnvironment(fn (): string => 'production');

    expect(implode(' ', findingsOf('wire')))->toContain('`APP_DEBUG` is on')->toContain('The default cache store [array] keeps nothing');
    config(['app.debug' => false, 'cache.default' => 'database']);
    expect(implode(' ', findingsOf('wire')))->not->toContain('APP_DEBUG', 'keeps nothing');
});

it("asks for the tables of the apps' connections", function () {
    foreach (['tokens', 'codes', 'consents', 'identities', 'clients'] as $table) {
        Schema::drop("halogen_oauth_{$table}");
    }

    expect(array_filter(findingsOf('wire'), fn (string $text): bool => str_contains($text, 'halogen_oauth_')))->toHaveCount(5);
});

it('asks for the address that apps find in production', function () {
    expect(implode(' ', findingsOf('wire')))->not->toContain('APP_URL');
    app()->detectEnvironment(fn (): string => 'production');

    expect(implode(' ', findingsOf('wire')))->toContain('`APP_URL` is [http://localhost]');
    config(['app.url' => 'https://desk.example.com']);
    expect(implode(' ', findingsOf('wire')))->not->toContain('APP_URL');
});

it("names a route that answers in place of the panel's metadata", function () {
    $hidden = fn (string $panel): array => array_values(array_filter(findingsOf($panel), fn (string $text): bool => str_contains($text, 'how to sign in')));
    expect($hidden('wire'))->toBe([])->and($hidden('feed'))->toBe([]);

    $panels = Route::getRoutes()->getRoutes();
    Route::setRoutes(new RouteCollection);
    Mcp::oauthRoutes();
    array_map(Route::getRoutes()->add(...), $panels);

    expect($hidden('wire'))->toHaveCount(1)
        ->and($hidden('wire')[0])->toContain('[.well-known/oauth-protected-resource/{path}] answers at [/.well-known/oauth-protected-resource/', '`Mcp::oauthRoutes()`')
        ->and($hidden('feed'))->toHaveCount(1);
});
