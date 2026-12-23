<?php

declare(strict_types=1);

use App\Enums\IssueStatus;
use App\Enums\Role;
use App\Models\AgendaItem;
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

it("reads a meetup's programme under its meetup alone", function () {
    $screen = script(Role::Editor);
    $item = AgendaItem::query()->whereKey(19)->firstOrFail();

    $screen('GET', "/meetups/{$item->meetup_id}/agenda-items")->assertOk()->assertJsonFragment(['id' => $item->id]);
    $screen('GET', "/meetups/{$item->meetup_id}/agenda-items/{$item->id}")->assertOk()->assertJsonPath('title', $item->title)->assertHeader('ETag');
    $screen('GET', '/meetups/'.($item->meetup_id + 1)."/agenda-items/{$item->id}")->assertNotFound();
    $screen('GET', "/agenda-items/{$item->id}")->assertNotFound();
    $screen('GET', '/meetups')->assertNotFound();
});

it("sends the week's issue on the queue and tells its status to the sender alone", function () {
    config(['queue.default' => 'database']);
    $issue = Issue::query()->where('status', IssueStatus::Scheduled)->whereRelation('publication', 'slug', 'forge')->firstOrFail();
    $scheduler = script(Role::Editor, AiScope::Actions);
    $run = $scheduler('POST', '/issues/actions/send-issue', ['selection' => ['keys' => [(string) $issue->id]]])->assertAccepted();
    $url = (string) $run->headers->get('Location');

    expect($run->json())->toBe(['run' => $url]);
    $scheduler('GET', $url)->assertOk()->assertJson(['action' => 'send-issue', 'status' => 'queued', 'progress' => 0]);
    script(Role::Viewer)('GET', $url)->assertNotFound();
});

it('leaves what a writer earns out of the search-engine script', function () {
    $seo = script(Role::Admin, AiScope::Read, AiScope::Write);
    $read = $seo('GET', '/posts/1')->assertOk()->assertJsonMissingPath('fee')->assertJsonMissingPath('version');
    $tag = ['If-Match' => (string) $read->headers->get('ETag')];

    $seo('PATCH', '/posts/1', ['seo_title' => 'What changes this week'])->assertStatus(428);
    $saved = $seo('PATCH', '/posts/1', ['seo_title' => 'What changes this week'], $tag)->assertOk()->assertJsonMissingPath('fee');
    $seo('PATCH', '/posts/1', ['seo_title' => 'Something else'], $tag)->assertStatus(412)->assertJsonPath('record.seo_title', 'What changes this week')->assertJsonMissingPath('record.fee');
    $seo('PATCH', '/posts/1', ['fee' => 1], ['If-Match' => (string) $saved->headers->get('ETag')])->assertUnprocessable()->assertJsonPath('errors.*.pointer', ['/fee']);
});

it("takes a delivery's report from the newsletter's provider", function () {
    $issue = Issue::query()->whereRelation('publication', 'slug', 'forge')->whereNotIn('id', Delivery::query()->select('issue_id'))->firstOrFail();
    $foreign = Issue::query()->whereRelation('publication', 'slug', '!=', 'forge')->whereNotIn('id', Delivery::query()->select('issue_id'))->firstOrFail();
    $provider = script(Role::Editor, AiScope::Read, AiScope::Write);
    $report = ['issue_id' => $issue->id, 'delivered' => 480, 'opened' => 0, 'bounced' => 5];

    $created = $provider('POST', '/deliveries', $report)->assertCreated()->assertExactJson($report)->assertHeaderMissing('ETag');
    $provider('POST', '/deliveries', $report)->assertUnprocessable()->assertJsonPath('errors.*.pointer', ['/issue_id']);
    $provider('POST', '/deliveries', [...$report, 'issue_id' => $foreign->id])->assertUnprocessable()->assertJsonPath('errors.*.pointer', ['/issue_id']);
    $provider('PATCH', (string) $created->headers->get('Location'), [...$report, 'opened' => 481])->assertUnprocessable()->assertJsonPath('errors.*.pointer', ['/opened']);
    $provider('PATCH', (string) $created->headers->get('Location'), [...$report, 'opened' => 212])->assertOk()->assertJsonPath('opened', 212);
    script(Role::Viewer, AiScope::Read, AiScope::Write)('POST', '/deliveries', $report)->assertForbidden();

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
