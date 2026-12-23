<?php

declare(strict_types=1);

use Halogen\Ai\Grant;
use Halogen\Schema\AiScope;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\WireTestCase;
use Illuminate\Support\Facades\Artisan;

use function Pest\Laravel\getJson;

uses(WireTestCase::class);

function openApi(string $panel): mixed
{
    expect(Artisan::call('halogen:openapi', ['--panel' => $panel]))->toBe(0);

    return json_decode(Artisan::output(), true, flags: JSON_THROW_ON_ERROR);
}

function partOf(mixed $document, string|int ...$path): mixed
{
    return array_reduce($path, fn (mixed $at, string|int $key): mixed => is_array($at) ? $at[$key] ?? null : null, $document);
}

/** @return list<string> */
function membersOf(mixed $document, string|int ...$path): array
{
    $part = partOf($document, ...$path);

    return is_array($part) ? array_map(strval(...), array_keys($part)) : [];
}

it('describes what the panel opens, the same for every token', function () {
    $token = WireTestCase::token(WireTestCase::editor(), 'feed', Grant::make(AiScope::Read)->only(['posts']));
    $document = WireTestCase::wire($token, 'GET', '/feed/api/openapi.json')->assertOk()->json();
    getJson('/feed/api/openapi.json')->assertUnauthorized();

    expect($document)->toEqual(openApi('feed'))
        ->and(partOf($document, 'openapi'))->toBe('3.1.0')
        ->and(partOf($document, 'servers', 0, 'url'))->toBe('http://localhost/feed/api')
        ->and(membersOf($document, 'paths'))->toEqualCanonicalizing(['/posts', '/posts/{key}', '/papers', '/papers/{key}', '/users', '/users/{key}', '/comments', '/comments/{key}', '/links-readers', '/links-readers/{key}'])
        ->and(membersOf($document, 'paths', '/posts/{key}'))->toEqualCanonicalizing(['get', 'patch'])
        ->and(membersOf($document, 'paths', '/posts/{key}', 'patch', 'responses'))->toContain('200', '204', '412', '428')
        ->and(membersOf($document, 'paths', '/comments/{key}', 'patch', 'responses'))->not->toContain('428');
});

it('describes no field that the API withholds', function () {
    $document = openApi('feed');
    $record = fn (string $slug): array => membersOf($document, 'components', 'schemas', "{$slug}.record", 'properties');

    expect($record('posts'))->toContain('title', 'fee')
        ->and($record('posts'))->not->toContain('status')
        ->and($record('users'))->toContain('email')
        ->and($record('users'))->not->toContain('password')
        ->and($record('papers'))->toContain('title')
        ->and($record('papers'))->not->toContain('cover')
        ->and($record('comments'))->toBe(['post_id', 'said'])
        ->and(membersOf($document, 'paths', '/papers', 'post', 'requestBody', 'content', 'application/json', 'schema', 'properties'))->toContain('title')
        ->and(membersOf($document, 'paths', '/papers', 'post', 'requestBody', 'content', 'application/json', 'schema', 'properties'))->not->toContain('cover');
});

it('refers only to what it holds and names each operation once', function (string $panel) {
    $document = openApi($panel);
    preg_match_all('~"\$ref":"#/([^"]+)"~', json_encode($document, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES), $refs);
    $operations = [];
    foreach (membersOf($document, 'paths') as $path) {
        foreach (membersOf($document, 'paths', $path) as $method) {
            $operations[] = partOf($document, 'paths', $path, $method, 'operationId');
        }
    }

    expect($refs[1])->not->toBeEmpty()
        ->and(array_filter($refs[1], fn (string $ref): bool => partOf($document, ...explode('/', $ref)) === null))->toBe([])
        ->and(array_unique($operations, SORT_REGULAR))->toBe($operations);
})->with(['wire', 'feed']);

it('describes the actions, the relationships and the tenant of the URL', function () {
    $forge = Publication::query()->forceCreate(['name' => 'Forge', 'slug' => 'forge']);
    $document = WireTestCase::wire(WireTestCase::token(WireTestCase::editor('editor', $forge)), 'GET', '/wire/forge/api/openapi.json')->assertOk()->json();

    expect(partOf($document, 'servers', 0, 'url'))->toBe('http://localhost/wire/{tenant}/api')
        ->and(membersOf($document, 'paths'))->toContain('/articles/actions/move', '/articles/actions/move-selected', '/series/{key}/relationships/tags', '/actions/clear-reports', '/runs/{id}')
        ->and(membersOf($document, 'paths'))->not->toContain('/tags')
        ->and(partOf($document, 'paths', '/articles/actions/move', 'post', 'requestBody', 'content', 'application/json', 'schema', 'properties', 'selection', 'properties', 'keys', 'maxItems'))->toBe(1)
        ->and(membersOf($document, 'components', 'schemas', 'series.record', 'properties'))->toContain('title')
        ->and(membersOf($document, 'components', 'schemas', 'series.record', 'properties'))->not->toContain('beat');
});

it('writes the document to a file, and tells which panel serves no API', function () {
    $path = (string) tempnam(sys_get_temp_dir(), 'openapi');
    expect(Artisan::call('halogen:openapi', ['--panel' => 'feed', '--output' => $path]))->toBe(0)
        ->and(json_decode((string) file_get_contents($path), true))->toEqual(openApi('feed'))
        ->and(Artisan::call('halogen:openapi', ['--panel' => 'nowhere']))->toBe(1);
});
