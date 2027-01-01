<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Post;
use App\Models\User;
use App\Notifications\Invitation;
use Halogen\Accounts\EmailChangeLink;
use Halogen\Accounts\EmailChangeNotice;
use Halogen\Accounts\ResetPasswordLink;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Notification as PanelNotification;
use Halogen\Schema\AiScope;
use Illuminate\Notifications\AnonymousNotifiable;
use Illuminate\Notifications\DatabaseNotification;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Hash;
use Illuminate\Support\Facades\Notification;
use Illuminate\Support\Facades\Process;
use Illuminate\Support\Facades\Session;
use Illuminate\Support\Str;
use Illuminate\Testing\TestResponse;
use Laravel\Socialite\Facades\Socialite;
use Laravel\Socialite\Two\User as SocialUser;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertAuthenticatedAs;
use function Pest\Laravel\assertDatabaseHas;
use function Pest\Laravel\assertDatabaseMissing;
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

it('leaves the portal for the magazine\'s login page, which Inertia can\'t draw', function () {
    $version = get('/write/register')->assertOk()->inertiaPage()['version'];

    get('/write', ['X-Inertia' => 'true', 'X-Inertia-Version' => $version])->assertStatus(409)->assertHeader('X-Inertia-Location', url('/login'));
});

it('keeps the editors out of the portal', function () {
    actingAs(persona(Role::Editor));

    get('/write/forge/drafts')->assertForbidden();
});

it('hands a freelance writer\'s posts over and erases the writer from the panels\' tables as their account goes', function () {
    $bao = persona(Role::Contributor);
    $posts = $bao->posts()->pluck('id');
    $message = (string) Str::ulid();
    DB::table('halogen_discussion_messages')->insert([
        'id' => $message,
        'panel' => '/admin',
        'context_type' => 'posts',
        'context_key' => (string) $bao->posts()->firstOrFail()->id,
        'user_id' => $bao->id,
        'body' => 'Call me on 555-0142.',
        'mentions' => '[]',
        'created_at' => now(),
    ]);
    app(AccessTokens::class)->create('write', $bao, 'Drafting', Grant::make(AiScope::Read));
    $bao->notifications()->create(['id' => (string) Str::uuid(), 'type' => PanelNotification::TYPE, 'data' => ['title' => 'Your draft came back']]);
    actingAs($bao);
    post('/write/confirm-password', ['password' => 'password']);
    delete('/write/forge/profile')->assertRedirect('/write');

    assertModelMissing($bao);
    expect($posts)->not->toBeEmpty()->and(Post::query()->whereKey($posts)->count())->toBe($posts->count())
        ->and(Post::query()->whereKey($posts)->with('user')->get()->every(fn (Post $post): bool => $post->user?->role->canEdit() === true))->toBeTrue();
    assertDatabaseHas('halogen_discussion_messages', ['id' => $message, 'user_id' => null, 'body' => '']);
    assertDatabaseMissing('halogen_access_tokens', ['tokenable_id' => $bao->id]);
    assertDatabaseMissing('notifications', ['notifiable_id' => $bao->id]);
});

it('changes an email address once its owner opens the link', function () {
    Notification::fake();
    $an = persona(Role::Author);
    $old = $an->email;
    actingAs($an);
    $profile = ['name' => 'An P.', 'bio' => null, 'avatar' => $an->avatar, 'locale' => 'en'];

    patchJson('/admin/forge/profile', [...$profile, 'email' => 'an@example.org'])->assertJsonValidationErrors('current_password');
    // An address of a colleague gets the same answer.
    foreach ([persona(Role::Admin)->email, 'An@Example.org'] as $email) {
        patchJson('/admin/forge/profile', [...$profile, 'email' => $email, 'current_password' => 'password'])
            ->assertRedirect('/admin/forge/profile')
            ->assertInertiaFlash('toasts.0.status', 'info');
    }
    expect($an->refresh()->only('name', 'email'))->toBe(['name' => 'An P.', 'email' => $old]);

    $link = null;
    Notification::assertSentOnDemand(EmailChangeNotice::class, fn (EmailChangeNotice $mail, array $channels, AnonymousNotifiable $to): bool => $to->routes === ['mail' => $old]);
    Notification::assertSentOnDemand(EmailChangeLink::class, function (EmailChangeLink $mail, array $channels, AnonymousNotifiable $to) use (&$link): bool {
        $link = $mail->url;

        return $to->routes === ['mail' => 'an@example.org'];
    });
    get((string) $link)->assertRedirect('/admin');
    expect($an->refresh()->email)->toBe('an@example.org')->and($an->hasVerifiedEmail())->toBeTrue();
    TestCase::assertActivityLogged('email_change_requested', by: $an);
    TestCase::assertActivityLogged('email_changed', by: $an);
});

it('logs staff in with the GitHub account that verified their address, and never opens an account', function () {
    expect(get('/admin/login')->inertiaProps())->not->toHaveKey('socialProviders');
    get('/admin/auth/github/redirect')->assertNotFound();

    config(['services.github.client_id' => 'forge', 'services.github.client_secret' => 'secret']);
    expect(get('/admin/login')->inertiaProps('socialProviders.0.label'))->toBe('GitHub');
    $accounts = User::query()->count();
    $returns = function (string $email, ?string $verified): TestResponse {
        Socialite::fake('github', SocialUser::fake(['id' => '42', 'email' => $verified, 'name' => 'Staff'])->setRaw(['email' => $email]));

        return get('/admin/auth/github/callback');
    };
    $returns('author@example.com', null)->assertRedirect('/admin/login');
    $returns('unknown@example.com', 'unknown@example.com')->assertRedirect('/admin/login');
    assertGuest();
    $returns('test@example.com', 'test@example.com')->assertRedirect('/admin/multi-factor-authentication/challenge');
    assertGuest();
    $returns('author@example.com', 'Author@Example.com')->assertRedirect('/admin');
    assertAuthenticatedAs(persona(Role::Author));
    expect(User::query()->count())->toBe($accounts);
});

it('invites a group of colleagues to the title that the admin works in', function () {
    Notification::fake();
    $admin = persona(Role::Admin);
    $invite = '/admin/forge/website/settings/actions/invite-staff';
    $hoa = ['name' => 'Hoa Le', 'email' => 'Hoa@example.test', 'role' => 'author'];
    actingAs(persona(Role::Editor));
    postJson($invite, ['staff' => [$hoa]])->assertForbidden();

    actingAs($admin);
    postJson($invite, ['staff' => [$hoa]])->assertStatus(423);
    post('/admin/confirm-password', ['code' => TestCase::appAuthenticationCode($admin)]);
    $accounts = User::query()->count();
    postJson($invite, ['staff' => []])->assertJsonValidationErrors('staff');
    postJson($invite, ['staff' => [[...$hoa, 'role' => 'owner']]])->assertJsonValidationErrors('staff.0.role');
    postJson($invite, ['staff' => [$hoa, [...$hoa, 'email' => 'hoa@example.test'], [...$hoa, 'email' => 'AUTHOR@example.com']]])
        ->assertJsonValidationErrors(['staff.1.email' => 'Already has an account', 'staff.2.email' => 'Already has an account'])
        ->assertJsonMissingValidationErrors('staff.0.email');
    expect(User::query()->count())->toBe($accounts);
    Notification::assertNothingSent();

    postJson($invite, ['staff' => [$hoa, ['name' => 'Gia Huynh', 'email' => 'gia@example.test', 'role' => 'moderator']]])->assertInertiaFlash('toasts.0.title', '2 colleagues invited');
    foreach (['hoa@example.test' => Role::Author, 'gia@example.test' => Role::Moderator] as $email => $role) {
        $colleague = User::query()->where('email', $email)->sole();
        expect($colleague->role)->toBe($role)->and($colleague->hasVerifiedEmail())->toBeFalse()->and($colleague->publications()->pluck('slug')->all())->toBe(['forge']);
        Notification::assertSentTo($colleague, Invitation::class);
    }
});

it('gives an invited colleague the role and the title of the invitation alone, by a link that works once', function () {
    Notification::fake();
    actingAs(persona(Role::Admin));
    post('/admin/forge/staff', ['name' => 'Hoa Le', 'email' => 'hoa@example.test', 'role' => 'author', 'categories' => []])->assertSessionHasNoErrors();
    Auth::logout();
    Session::invalidate();
    $hoa = User::query()->where('email', 'hoa@example.test')->sole();
    postJson('/admin/forgot-password', ['email' => 'hoa@example.test'])->assertRedirect();
    $mail = Notification::sent($hoa, ResetPasswordLink::class)->sole();
    assert($mail instanceof ResetPasswordLink);

    $input = ['email' => 'hoa@example.test', 'token' => $mail->token, 'password' => 'a-long-password', 'password_confirmation' => 'a-long-password'];
    $more = ['role' => 'admin', 'publication' => 'foundry', 'publication_id' => 2];
    postJson('/admin/reset-password?'.http_build_query($more), [...$input, ...$more, 'token' => 'another'])->assertJsonValidationErrors('email');
    postJson('/admin/reset-password?'.http_build_query($more), [...$input, ...$more])->assertRedirect('/admin/login');
    expect($hoa->refresh()->role)->toBe(Role::Author)->and($hoa->publications()->pluck('slug')->all())->toBe(['forge'])
        ->and(Hash::check('a-long-password', $hoa->password))->toBeTrue();
    postJson('/admin/reset-password', [...$input, 'password' => 'another-password', 'password_confirmation' => 'another-password'])->assertJsonValidationErrors('email');
    expect(Hash::check('a-long-password', $hoa->refresh()->password))->toBeTrue();
});

it('lets an admin see a writer\'s panel, and nobody another admin\'s', function () {
    $an = persona(Role::Author);
    $admin = persona(Role::Admin);
    actingAs(persona(Role::Editor));
    postJson("/admin/forge/staff/{$an->id}/actions/impersonate")->assertForbidden();
    $second = User::query()->where('role', Role::Viewer)->firstOrFail();
    $second->forceFill(['role' => Role::Admin, 'locale' => 'en', 'has_email_authentication' => true])->save();

    actingAs($admin);
    postJson("/admin/forge/staff/{$second->id}/actions/impersonate")->assertForbidden();
    get((string) postJson("/admin/forge/staff/{$an->id}/actions/impersonate")->assertRedirect()->headers->get('Location'))->assertRedirect('/admin');
    expect(Auth::id())->toBe($an->id);
    get('/admin/forge/staff/create')->assertForbidden();

    $admin->delete();
    actingAs($second);
    expect(get('/admin/forge/activity?filter[event][]=authorization_denied')->assertOk()->inertiaProps('records.data.0.actor'))->toBe('An Pham (Author), by another user');
});

it('changes a colleague\'s role once the admin confirms with their app', function () {
    $an = persona(Role::Author);
    $admin = persona(Role::Admin);
    actingAs($admin);

    postJson("/admin/forge/staff/{$an->id}/actions/change-role", ['role' => 'editor'])->assertStatus(423);
    post('/admin/confirm-password', ['code' => TestCase::appAuthenticationCode($admin)]);
    post("/admin/forge/staff/{$an->id}/actions/change-role", ['role' => 'editor'])->assertInertiaFlash('toasts.0.title', 'Role changed');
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
    expect($edit->getContent())->not->toContain($old)->and($edit->inertiaProps('formActions'))->toHaveKey('regenerate-api-token');

    $token = postJson('/admin/forge/staff/form-actions/regenerate-api-token', ['action' => 'update', 'key' => $leaving->id, 'state' => ['api_token' => $old]])->assertOk()->json('state.api_token');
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
