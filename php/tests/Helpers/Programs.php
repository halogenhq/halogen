<?php

declare(strict_types=1);

use Halogen\Tests\WireTestCase;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\call;

const CALLBACK = 'http://127.0.0.1:3000/callback';
const FORGE_API = 'http://localhost/wire/forge/api';

/**
 * @param  array<string, mixed>  $params
 * @param  array<string, mixed>  $client  Its capabilities.
 * @return TestResponse<Response>
 */
function mcp(string $token, string $method, array $params = [], array $client = [], string $path = '/wire/forge/mcp'): TestResponse
{
    $name = $params['name'] ?? $params['taskId'] ?? $params['uri'] ?? null;

    return WireTestCase::wire($token, 'POST', $path, [
        'jsonrpc' => '2.0',
        'id' => 1,
        'method' => $method,
        'params' => [...$params, '_meta' => ['io.modelcontextprotocol/protocolVersion' => '2026-07-28', 'io.modelcontextprotocol/clientCapabilities' => (object) $client]],
    ], ['Mcp-Protocol-Version' => '2026-07-28', 'Mcp-Method' => $method, ...(is_string($name) ? ['Mcp-Name' => $name] : [])]);
}

/**
 * @param  array<string, mixed>  $arguments
 * @param  array<string, mixed>  $with  The rest of the call's params.
 * @param  array<string, mixed>  $client
 * @return TestResponse<Response>
 */
function tool(string $token, string $name, array $arguments = [], array $with = [], array $client = [], string $path = '/wire/forge/mcp'): TestResponse
{
    return mcp($token, 'tools/call', ['name' => $name, 'arguments' => (object) $arguments, ...$with], $client, $path);
}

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

/** @return list<object{tools: list<string>, instructions: string, widgets: list<string>, tool: object{description: string, parameters: object}}> */
function assistantCases(string $file): array
{
    /** @var object{cases: list<object{tools: list<string>, instructions: string, widgets: list<string>, tool: object{description: string, parameters: object}}>} $shared */
    $shared = json_decode((string) file_get_contents(dirname(__DIR__, 3)."/conformance/assistant/{$file}.json"), flags: JSON_THROW_ON_ERROR);

    return $shared->cases;
}

/** @param array<string, string> $changes */
function authorizeUrl(string $client, array $changes = []): string
{
    return '/wire/oauth/authorize?'.http_build_query(array_filter([
        'response_type' => 'code', 'client_id' => $client, 'redirect_uri' => CALLBACK, 'state' => 'xyz', 'scope' => 'read',
        'code_challenge' => rtrim(strtr(base64_encode(hash('sha256', str_repeat('v', 43), true)), '+/', '-_'), '='),
        'code_challenge_method' => 'S256', 'resource' => FORGE_API, ...$changes,
    ]));
}
