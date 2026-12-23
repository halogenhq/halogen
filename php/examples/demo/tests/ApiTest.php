<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Delivery;
use App\Models\Issue;
use App\Models\User;
use Halogen\Ai\AccessToken;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Schema\AiScope;
use Halogen\Testing\HalogenPage;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\delete;
use function Pest\Laravel\get;
use function Pest\Laravel\json;

/**
 * A script on the token of a member of the staff.
 *
 * @return Closure(string, string, array<string, mixed>=, array<string, string>=): TestResponse<Response>
 */
function script(Role $role, AiScope $scope = AiScope::Read, AiScope ...$others): Closure
{
    $user = User::query()->where('role', $role)->oldest('id')->firstOrFail();
    $token = app(AccessTokens::class)->create('admin', $user, 'Script', Grant::make($scope, ...$others))->plainText;

    return fn (string $method, string $path, array $body = [], array $headers = []): TestResponse => json($method, str_starts_with($path, 'http') ? $path : "/admin/forge/api{$path}", $body, ['Authorization' => "Bearer {$token}", ...$headers]);
}

it("takes no delivery's report on another title's issue, and shows none on a page", function () {
    $foreign = Issue::query()->whereRelation('publication', 'slug', '!=', 'forge')->whereNotIn('id', Delivery::query()->select('issue_id'))->firstOrFail();
    script(Role::Editor, AiScope::Read, AiScope::Write)('POST', '/deliveries', ['issue_id' => $foreign->id, 'delivered' => 480, 'opened' => 0, 'bounced' => 5])
        ->assertUnprocessable()->assertJsonPath('errors.*.pointer', ['/issue_id']);

    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    get('/admin/forge/deliveries')->assertNotFound();
});

it("lets an admin end a colleague's AI access, and nobody else", function () {
    [$admin, $editor, $author] = array_map(fn (Role $role): User => User::query()->where('role', $role)->oldest('id')->firstOrFail(), [Role::Admin, Role::Editor, Role::Author]);
    $token = app(AccessTokens::class)->create('admin', $author, 'Drafts', Grant::make(AiScope::Read))->token;
    $page = "/admin/forge/staff/{$author->id}";

    actingAs($editor);
    expect(HalogenPage::from(get($page)->assertOk())->props->aiAccess)->toBeNull();
    delete("{$page}/access-tokens/{$token->id}")->assertForbidden();
    actingAs($admin);
    expect(data_get(HalogenPage::from(get($page)->assertOk())->props, 'aiAccess.tokens.0.name'))->toBe('Drafts');
    delete("{$page}/access-tokens/{$token->id}")->assertRedirect();
    expect(AccessToken::query()->whereKey($token->id)->exists())->toBeFalse();
});
