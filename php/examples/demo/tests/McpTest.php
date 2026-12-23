<?php

declare(strict_types=1);

use App\Admin\Actions\PurgeCache;
use App\Enums\Role;
use App\Models\Post;
use App\Models\User;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Schema\AiScope;
use Illuminate\Support\Facades\Cache;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\postJson;

/**
 * The AI client of a member of the staff, which asks its user for a yes in a form.
 *
 * @return Closure(string, array<string, mixed>, TestResponse<Response>=): TestResponse<Response>
 */
function client(Role $role, ?Grant $grant = null, string $panel = 'admin'): Closure
{
    $user = User::query()->where('role', $role)->oldest('id')->firstOrFail();
    $token = app(AccessTokens::class)->create($panel, $user, 'Client', $grant ?? Grant::make(...AiScope::cases()))->plainText;

    return fn (string $tool, array $arguments, ?TestResponse $asked = null): TestResponse => postJson("/{$panel}/forge/mcp", [
        'jsonrpc' => '2.0',
        'id' => 1,
        'method' => 'tools/call',
        'params' => [
            'name' => $tool,
            'arguments' => (object) $arguments,
            ...($asked === null ? [] : ['requestState' => $asked->json('result.requestState'), 'inputResponses' => ['confirm' => ['action' => 'accept', 'content' => ['confirm' => true]]]]),
            '_meta' => ['io.modelcontextprotocol/protocolVersion' => '2026-07-28', 'io.modelcontextprotocol/clientCapabilities' => ['elicitation' => ['form' => (object) []]]],
        ],
    ], ['Authorization' => "Bearer {$token}", 'Mcp-Protocol-Version' => '2026-07-28', 'Mcp-Method' => 'tools/call', 'Mcp-Name' => $tool])->assertOk();
}

it('tells no client what a writer earns, a token of the staff or where a commenter writes from', function () {
    $desk = client(Role::Admin);
    $names = fn (string $slug): mixed => $desk('describe-resources', ['resource' => $slug])->json('result.structuredContent.resources.0.fields.*.name');

    expect($names('posts'))->toContain('title')->and(json_encode($names('posts')))->not->toContain('"fee"')
        ->and(json_encode($names('staff')))->not->toContain('api_token')
        ->and(json_encode($names('comments')))->not->toContain('author_email');
    $desk('describe-resources', ['resource' => 'subscribers'])->assertJsonPath('result.structuredContent.error', 'not_found');
});

it("purges the website's cache for whom the settings are, once they said yes", function () {
    client(Role::Viewer)('run-action', ['action' => 'purge-cache'])->assertJsonPath('result.structuredContent.error', 'forbidden');
    $admin = client(Role::Admin);
    $asked = $admin('run-action', ['action' => 'purge-cache'])->assertJsonPath('result.resultType', 'input_required');
    expect(Cache::get(PurgeCache::GENERATION))->toBeNull();

    $admin('run-action', ['action' => 'purge-cache'], $asked)->assertJsonPath('result.isError', false);
    expect(Cache::get(PurgeCache::GENERATION))->toBe(1);
});

it('reads a writer their own drafts at the portal alone', function () {
    $writer = User::query()->where('role', Role::Author)->oldest('id')->firstOrFail();
    $drafts = client(Role::Author, panel: 'write')('list-records', ['resource' => 'drafts', 'per_page' => 50]);
    $keys = $drafts->json('result.structuredContent.records.*.key');

    expect($keys)->toBeArray()->and($keys === [])->toBeFalse()
        ->and(Post::query()->whereKey($keys)->where('user_id', '!=', $writer->id)->count())->toBe(0);
});
