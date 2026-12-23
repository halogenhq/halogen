<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Post;
use App\Models\User;
use Halogen\Accounts\VerifyEmailLink;
use Illuminate\Notifications\DatabaseNotification;
use Illuminate\Support\Facades\Hash;
use Illuminate\Support\Facades\Notification;
use Illuminate\Support\Facades\Process;
use Illuminate\Support\Str;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertAuthenticatedAs;
use function Pest\Laravel\assertGuest;
use function Pest\Laravel\assertModelMissing;
use function Pest\Laravel\delete;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

it('leads a writer through the magazine\'s login page to their drafts', function () {
    $bao = persona(Role::Contributor);
    get('/write/forge/drafts')->assertRedirect('/login');
    get('/login')->assertOk()->assertSee(route('halogen.write.register'));

    from('/login')->post('/login', ['email' => $bao->email, 'password' => 'wrong'])->assertRedirect('/login')->assertSessionHasErrors('email');
    post('/login', ['email' => $bao->email, 'password' => 'password'])->assertRedirect('/write/forge/drafts');
    assertAuthenticatedAs($bao);
    $drafts = get('/write/forge/drafts')->assertOk();
    expect($drafts->inertiaProps('panel.locale'))->toBe('vi')->and($drafts->inertiaProps('records.total'))->toBe($bao->posts()->where('published', false)->whereRelation('publication', 'slug', 'forge')->count());
});

it('keeps the editors out of the portal', function () {
    actingAs(persona(Role::Editor));

    get('/write/forge/drafts')->assertForbidden();
});

it('hands a freelance writer\'s posts over before their account goes', function () {
    $bao = persona(Role::Contributor);
    $posts = $bao->posts()->pluck('id');
    actingAs($bao);
    post('/write/confirm-password', ['password' => 'password']);
    delete('/write/forge/profile')->assertRedirect('/write');

    assertModelMissing($bao);
    expect($posts)->not->toBeEmpty()->and(Post::query()->whereKey($posts)->count())->toBe($posts->count())
        ->and(Post::query()->whereKey($posts)->with('user')->get()->every(fn (Post $post): bool => $post->user?->role->canEdit() === true))->toBeTrue();
});

it('changes an email address with the current password, once nobody else has it', function () {
    Notification::fake();
    $an = persona(Role::Author);
    actingAs($an);
    $profile = ['name' => $an->name, 'bio' => null, 'avatar' => $an->avatar, 'locale' => 'en'];

    patchJson('/admin/forge/profile', [...$profile, 'email' => persona(Role::Admin)->email, 'current_password' => 'password'])->assertJsonValidationErrors('email');
    patchJson('/admin/forge/profile', [...$profile, 'email' => 'an@example.org'])->assertJsonValidationErrors('current_password');
    patchJson('/admin/forge/profile', [...$profile, 'email' => 'an@example.org', 'current_password' => 'password'])->assertRedirect('/admin/forge/profile');

    expect($an->refresh()->hasVerifiedEmail())->toBeFalse();
    Notification::assertSentTo($an, VerifyEmailLink::class);
});

it('changes a colleague\'s role once the admin confirms with their app', function () {
    $an = persona(Role::Author);
    $admin = persona(Role::Admin);
    actingAs($admin);

    postJson("/admin/forge/staff/{$an->id}/actions/change-role", ['role' => 'editor'])->assertStatus(423);
    post('/admin/confirm-password', ['code' => TestCase::appAuthenticationCode($admin)]);
    post("/admin/forge/staff/{$an->id}/actions/change-role", ['role' => 'editor'])->assertInertiaFlash('toasts.0.title', 'Role changed.');
    expect($an->refresh()->role)->toBe(Role::Editor);
});

it('opens one account for an address, whatever its case', function () {
    $input = ['name' => 'Mai Ly', 'password' => 'a-long-password', 'password_confirmation' => 'a-long-password'];
    postJson('/write/register', [...$input, 'email' => strtoupper(persona(Role::Author)->email)])->assertJsonValidationErrors('email');
    postJson('/write/register', [...$input, 'email' => 'Mai@example.test'])->assertRedirect('/write/verify-email');

    $mai = User::query()->where('email', 'mai@example.test')->firstOrFail();
    expect($mai->role)->toBe(Role::Contributor)->and(Hash::check('a-long-password', $mai->password))->toBeTrue();
});

it('boots the portal', function () {
    TestCase::assertPanelBoots('write');
});

it('warns the staff once of a password guessed at either login, in their language', function () {
    $bao = persona(Role::Contributor);
    $moderator = persona(Role::Moderator);
    foreach (['/login' => $bao->email, '/admin/login' => $moderator->email] as $login => $email) {
        foreach (range(1, 5) as $_) {
            postJson($login, ['email' => $email, 'password' => 'wrong'])->assertJsonValidationErrorFor('email');
        }
        // The right password waits too, and a second refusal sends no second warning.
        foreach (range(1, 2) as $_) {
            postJson($login, ['email' => Str::upper($email), 'password' => 'password'])->assertJsonValidationErrorFor('email');
        }
        assertGuest();
    }

    foreach ([[$bao, 'Đăng nhập của bạn đã bị tạm chặn'], [$moderator, 'Đăng nhập của bạn đã bị tạm chặn']] as [$member, $title]) {
        $warnings = $member->notifications()->get()->filter(fn (DatabaseNotification $kept): bool => ($kept->data['title'] ?? null) === $title);
        expect($warnings)->toHaveCount(1)->and($warnings->first()?->data['body'])->toContain('127.0.0.1');
    }
});

it('puts a new API token in an admin\'s form, and writes it with the save', function () {
    actingAs(persona(Role::Admin));
    $leaving = persona(Role::Contributor);
    $leaving->forceFill(['api_token' => $old = Str::random(40)])->save();
    $url = "/admin/forge/staff/{$leaving->id}";
    $edit = get("{$url}/edit")->assertOk();
    expect($edit->inertiaProps('record.api_token'))->toBe($old)->and($edit->inertiaProps('formActions'))->toHaveKey('regenerate-api-token');

    $token = postJson('/admin/forge/staff/form-actions/regenerate-api-token', ['action' => 'update', 'key' => $leaving->id, 'state' => ['api_token' => $old]])->assertOk()->json('state.api_token');
    assert(is_string($token));
    expect(strlen($token))->toBe(40)->and($token === $old)->toBeFalse()
        ->and($leaving->refresh()->api_token)->toBe($old);

    patchJson($url, [...$leaving->only('name', 'email', 'bio', 'timezone'), 'categories' => [], 'api_token' => $token])->assertRedirect();
    expect($leaving->refresh()->api_token)->toBe($token);
});

it('keeps the API tokens from everyone but the admins', function () {
    actingAs(persona(Role::Editor));
    $writer = persona(Role::Author);
    $writer->forceFill(['api_token' => $kept = Str::random(40)])->save();
    $url = "/admin/forge/staff/{$writer->id}";
    $edit = get("{$url}/edit")->assertOk();

    expect($edit->getContent())->not->toContain($kept)->and($edit->inertiaProps('formActions'))->not->toHaveKey('regenerate-api-token');
    postJson('/admin/forge/staff/form-actions/regenerate-api-token', ['action' => 'update', 'key' => $writer->id, 'state' => []])->assertNotFound();
    patchJson($url, [...$writer->only('name', 'email', 'bio', 'timezone'), 'categories' => [], 'api_token' => 'tok_forged'])->assertRedirect();
    expect($writer->refresh()->api_token)->toBe($kept);
});

it('saves a changed password without the profile\'s other changes', function () {
    actingAs(persona(Role::Admin));
    $member = persona(Role::Author);
    $name = $member->name;
    $url = "/admin/forge/staff/{$member->id}";
    $version = get("{$url}/edit")->inertiaProps('record._version');

    patchJson("{$url}?_section=1", ['password' => 'a new password', 'password_confirmation' => 'a new password', '_version' => $version])->assertRedirectContains("{$url}/edit");
    expect(Hash::check('a new password', $member->refresh()->password))->toBeTrue()
        ->and($member->name)->toBe($name);
});

it('resets the demo of a deployment that names the command, for any visitor', function (array $environment) {
    Process::fake();
    actingAs(persona(Role::Viewer));
    get('/admin/forge/posts')->assertSee('reset-demo');

    postJson('/admin/forge/user-menu/actions/reset-demo')->assertRedirect('/admin');
    Process::assertRan('php artisan migrate:fresh --seed --force');
    postJson('/admin/forge/user-menu/actions/reset-demo');
    Process::assertRanTimes('php artisan migrate:fresh --seed --force', 1);
})->with([[['DEMO_RESET_COMMAND' => 'php artisan migrate:fresh --seed --force']]]);

it('offers no reset elsewhere', function () {
    actingAs(persona(Role::Admin));

    get('/admin/forge/posts')->assertDontSee('reset-demo');
    postJson('/admin/forge/user-menu/actions/reset-demo')->assertNotFound();
});
