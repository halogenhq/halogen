<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Post;
use App\Models\User;
use Halogen\Accounts\VerifyEmailLink;
use Illuminate\Support\Facades\Hash;
use Illuminate\Support\Facades\Notification;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertAuthenticatedAs;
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
