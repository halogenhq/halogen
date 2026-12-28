<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Delivery;
use App\Models\Issue;
use App\Models\User;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Schema\AiScope;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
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
