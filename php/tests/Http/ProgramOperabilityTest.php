<?php

declare(strict_types=1);

use Halogen\Doctor\Checkup;
use Halogen\Tests\MigratedTables;
use Halogen\Tests\WireTestCase;
use Illuminate\Support\Facades\Schema;

use function Pest\Laravel\get;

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
    expect(array_values(array_diff(findingsOf('feed'), $before)))->toBe(['The database has no table [halogen_access_tokens]: run `php artisan vendor:publish --tag=halogen-ai-migrations`, then `php artisan migrate`.']);
    get('/feed/ready')->assertStatus(503);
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
