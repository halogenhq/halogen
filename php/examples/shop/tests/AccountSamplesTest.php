<?php

declare(strict_types=1);

use App\Admin\CustomerResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Carbon\CarbonInterval;
use Docs\Policies\OrderPolicy;
use Docs\Testing\OrderResource;
use Docs\Users\Company;
use Docs\Users\Factors;
use Docs\Users\Login\Acknowledge;
use Docs\Users\Login\Arrange;
use Docs\Users\Login\Lowercase;
use Docs\Users\Login\Network;
use Docs\Users\PasswordReset;
use Docs\Users\Profile;
use Docs\Users\Registration;
use Docs\Users\Snippets;
use Docs\Users\Social;
use Halogen\Accounts\EmailChangeLink;
use Halogen\Accounts\EmailChangeNotice;
use Halogen\Accounts\ResetPasswordLink;
use Halogen\Accounts\VerifyEmailLink;
use Halogen\Action\HasDefinition;
use Halogen\Events\AccountDeleted;
use Halogen\Panel;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Http\Client\Request;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Hash;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Notification;
use Illuminate\Support\Facades\Route;
use Illuminate\Support\Facades\Schema;
use Illuminate\Support\Sleep;
use Laravel\Socialite\Facades\Socialite;
use Laravel\Socialite\Two\User as SocialUser;
use Tests\ActionSampleResource;
use Tests\Samples\Team;
use Tests\ServesPanel;

use function Pest\Laravel\assertAuthenticatedAs;
use function Pest\Laravel\assertGuest;
use function Pest\Laravel\delete;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\patch;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;
use function Pest\Laravel\travel;
use function Pest\Laravel\withServerVariables;

/** @return array<array-key, mixed> */
function formScene(string $id): array
{
    return decoded(json_decode((string) file_get_contents(scene($id))))['form'];
}

const REGISTRANT = ['name' => 'Ana Lima', 'password' => 'correct horse battery staple', 'password_confirmation' => 'correct horse battery staple'];

beforeEach(function () {
    Sleep::fake();
    Notification::fake();
});

it('draws the form that the preview shows', function (Panel $panel, string $path, string $id) {
    ServesPanel::serve($panel);

    expect(decoded(get("/admin/{$path}")->assertOk()->inertiaProps('form')))->toEqual(formScene("users-and-access/{$id}"));
})->with([
    [fn (): Panel => Snippets::accounts(), 'login', 'index/1'],
    [fn (): Panel => Snippets::hidden(), 'login', 'login/without-revealable-passwords'],
    [fn (): Panel => Snippets::ownLoginForm(), 'login', 'login/customize-auth-pages-1'],
    [fn (): Panel => ServesPanel::panel()->login(Arrange\TeamLogin::class), 'login', 'login/customize-auth-pages-3'],
    [fn (): Panel => ServesPanel::panel()->login(Network\TeamLogin::class), 'login', 'login/customize-auth-pages-4'],
    [fn (): Panel => ServesPanel::panel()->login(Acknowledge\TeamLogin::class), 'login', 'login/customize-auth-pages-5'],
    [fn (): Panel => Snippets::passwordReset(), 'forgot-password', 'password-reset/password-reset'],
    [fn (): Panel => Snippets::passwordResetPages(), 'forgot-password', 'password-reset/request-page'],
    [fn (): Panel => Snippets::passwordResetPages(), 'reset-password/token?email=ana@example.com', 'password-reset/reset-page'],
    [fn (): Panel => Snippets::registration(), 'register', 'registration/2'],
    [fn (): Panel => ServesPanel::panel()->registration(Registration\Rules\RegisterPage::class), 'register', 'registration/4'],
]);

it('logs in from the networks of the shop alone', function () {
    ServesPanel::serve(ServesPanel::panel()->login(Network\TeamLogin::class));
    $input = ['email' => member(Role::Staff)->email, 'password' => 'password'];

    postJson('/admin/login', $input)->assertJsonValidationErrors(['email' => 'Log in from the office or the warehouse.']);
    withServerVariables(['REMOTE_ADDR' => '203.0.113.20'])->post('/admin/login', $input)->assertRedirect('/admin');
});

it('logs in with the address in any case', function () {
    ServesPanel::serve(ServesPanel::panel()->login(Lowercase\TeamLogin::class));
    $staff = member(Role::Staff);

    postJson('/admin/login', ['email' => '', 'password' => 'password'])->assertJsonValidationErrors('email');
    post('/admin/login', ['email' => strtoupper($staff->email), 'password' => 'password'])->assertRedirect('/admin');
    assertAuthenticatedAs($staff);
});

it('takes as long to refuse an unknown address', function () {
    ServesPanel::serve(Snippets::timebox());

    post('/admin/login', ['email' => 'nobody@example.com', 'password' => 'password'])->assertSessionHasErrors('email');
    Sleep::assertSlept(fn (CarbonInterval $slept): bool => $slept->totalMilliseconds > 500 && $slept->totalMilliseconds <= 800);
});

it('asks whose account it is', function () {
    ServesPanel::serve(ServesPanel::panel()->login(Acknowledge\TeamLogin::class));
    $input = ['email' => member(Role::Staff)->email, 'password' => 'password'];

    postJson('/admin/login', $input)->assertJsonValidationErrors('acknowledges_team_account');
    post('/admin/login', [...$input, 'acknowledges_team_account' => true])->assertRedirect('/admin');
});

it('leaves the login to the page of the application', function () {
    Route::get('/login', fn (): string => 'Log in')->name('login');
    ServesPanel::serve(Snippets::ownLoginPage());

    get('/admin')->assertRedirect('/login');
});

it('emails a link that sets a password', function () {
    ServesPanel::serve(Snippets::passwordResetPages());
    $staff = member(Role::Staff);

    post('/admin/forgot-password', ['email' => 'nobody@example.com'])->assertSessionHasNoErrors();
    Notification::assertNothingSent();
    post('/admin/forgot-password', ['email' => $staff->email])->assertSessionHasNoErrors();
    $mail = Notification::sent($staff, ResetPasswordLink::class)->sole();
    assert($mail instanceof ResetPasswordLink);
    get($mail->url)->assertOk();

    post('/admin/reset-password', ['token' => $mail->token, 'email' => $staff->email, 'password' => 'a new password', 'password_confirmation' => 'a new password'])->assertRedirect('/admin/login');
    expect(Hash::check('a new password', $staff->refresh()->password))->toBeTrue();
});

it('sends reset links to the office alone', function () {
    ServesPanel::serve(ServesPanel::panel()->passwordResetPages(PasswordReset\Office\ForgotPassword::class, PasswordReset\NewPassword::class));

    postJson('/admin/forgot-password', ['email' => member(Role::Staff)->email])->assertJsonValidationErrors(['email' => 'Ask for a link from the office.']);
    withServerVariables(['REMOTE_ADDR' => '203.0.113.10'])->post('/admin/forgot-password', ['email' => member(Role::Staff)->email])->assertSessionHasNoErrors();
    Notification::assertSentTo(member(Role::Staff), ResetPasswordLink::class);
});

it('takes one account for an address, of the shop', function (string $email, string $message) {
    ServesPanel::serve(Snippets::registration());
    member(Role::Staff)->forceFill(['email' => 'ana@example.com'])->save();

    postJson('/admin/register', [...REGISTRANT, 'email' => $email])->assertJsonValidationErrors(['email' => $message]);
})->with([['ANA@example.com', 'taken'], ['ana@example.org', 'Sign up with your work address.']]);

it('brings a colleague to the panel once they verify their address', function () {
    ServesPanel::serve(Snippets::registration());
    post('/admin/register', [...REGISTRANT, 'email' => 'ana@example.com'])->assertRedirect('/admin/verify-email');
    $ana = User::query()->where('email', 'ana@example.com')->sole();
    assertAuthenticatedAs($ana);
    expect($ana->role)->toBe(Role::Staff);
    get('/admin')->assertRedirect('/admin/verify-email');

    $mail = Notification::sent($ana, VerifyEmailLink::class)->sole();
    assert($mail instanceof VerifyEmailLink);
    get($mail->url)->assertRedirect('/admin');
    expect($ana->refresh()->hasVerifiedEmail())->toBeTrue();
});

it('signs up who accepts the rules', function () {
    ServesPanel::serve(ServesPanel::panel()->registration(Registration\Rules\RegisterPage::class));

    postJson('/admin/register', [...REGISTRANT, 'email' => 'ana@example.org'])->assertJsonValidationErrors(['email', 'accepts_rules']);
    post('/admin/register', [...REGISTRANT, 'email' => 'ana@example.com', 'accepts_rules' => true])->assertRedirect('/admin');
});

it('edits the profile that the preview shows', function (Panel $panel, string $id) {
    ServesPanel::serve($panel);
    ServesPanel::signIn(Role::Admin);
    $shown = get('/admin/profile')->assertOk();
    $form = decoded($shown->inertiaProps('page.form'));
    $scene = formScene("users-and-access/profile/{$id}");
    // The preview's field may stay blank, where this one is required with a new address.
    data_forget($form, 'components.2.requiredWhen');
    data_forget($scene, 'components.2.nullable');

    expect($form)->toEqual($scene)
        ->and($shown->inertiaProps('record.name'))->toBe(member(Role::Admin)->name)
        ->and($shown->inertiaProps('panel.userMenu.groups.0.0.url'))->toBe('/admin/profile');
})->with([
    [fn (): Panel => Snippets::profile(), 'profile-page'],
    [fn (): Panel => Snippets::emailChange()->profile(Profile\Email\ProfilePage::class), '2'],
]);

it('saves the name of the user', function () {
    ServesPanel::serve(Snippets::profile());
    ServesPanel::signIn(Role::Staff);

    patch('/admin/profile', ['name' => 'Sam'])->assertRedirect('/admin/profile')->assertInertiaFlash('toasts.0.title', 'Profile saved.');
    expect(member(Role::Staff)->name)->toBe('Sam');
});

it('asks for the password before it mails the links of another address', function () {
    ServesPanel::serve(Snippets::emailChange()->profile(Profile\Email\ProfilePage::class));
    ServesPanel::signIn(Role::Staff);
    $staff = member(Role::Staff);
    $email = $staff->email;

    patch('/admin/profile', ['name' => 'Sam', 'email' => $email])->assertSessionHasNoErrors();
    patchJson('/admin/profile', ['name' => 'Sam', 'email' => 'sam@example.com'])->assertJsonValidationErrors('current_password');
    Notification::assertNothingSent();

    patch('/admin/profile', ['name' => 'Sam', 'email' => 'sam@example.com', 'current_password' => 'password'])->assertSessionHasNoErrors();
    expect($staff->refresh()->only(['name', 'email']))->toBe(['name' => 'Sam', 'email' => $email]);
    Notification::assertSentOnDemandTimes(EmailChangeLink::class);
    Notification::assertSentOnDemandTimes(EmailChangeNotice::class);
});

it('logs in with a username', function () {
    Schema::table('users', fn (Blueprint $table) => $table->string('username')->nullable()->unique());
    $staff = member(Role::Staff);
    $staff->forceFill(['username' => 'sam'])->save();
    ServesPanel::serve(Snippets::username());

    expect(decoded(get('/admin/login')->assertOk()->inertiaProps('form')))->toEqual(formScene('users-and-access/login/login-field'));
    postJson('/admin/login', ['username' => $staff->email, 'password' => 'password'])->assertJsonValidationErrors('username');
    post('/admin/login', ['username' => 'sam', 'password' => 'password'])->assertRedirect('/admin');
    assertAuthenticatedAs($staff);
});

it('logs in the user whose address GitHub verified', function () {
    ServesPanel::serve(Snippets::socialLogin());
    expect(get('/admin/login')->inertiaProps())->not->toHaveKey('socialProviders');

    config(['services.github.client_id' => 'shop', 'services.github.client_secret' => 'secret']);
    expect(get('/admin/login')->inertiaProps('socialProviders'))->toHaveCount(1);
    foreach (['nobody@example.com' => '/admin/login', member(Role::Staff)->email => '/admin'] as $email => $to) {
        Socialite::fake('github', SocialUser::fake(['id' => '1234', 'email' => $email]));
        get('/admin/auth/github/callback')->assertRedirect($to);
    }
    assertAuthenticatedAs(member(Role::Staff));
});

it('replaces the password of a user whose address was never verified', function () {
    Schema::table('users', fn (Blueprint $table) => $table->string('password')->nullable()->change());
    config(['auth.providers.users.model' => Social\User::class, 'services.github.client_id' => 'shop', 'services.github.client_secret' => 'secret']);
    Gate::define('open-admin', fn (Social\User $user): bool => true);
    ServesPanel::serve(Snippets::socialLogin());
    member(Role::Admin)->forceFill(['email_verified_at' => null])->save();

    foreach ([Role::Staff, Role::Admin] as $role) {
        auth()->logout();
        Socialite::fake('github', SocialUser::fake(['id' => '1234', 'email' => member($role)->email]));
        get('/admin/auth/github/callback')->assertRedirect('/admin');
    }
    expect(Social\User::query()->findOrFail(member(Role::Staff)->id)->password)->not->toBeNull()
        ->and(Social\User::query()->findOrFail(member(Role::Admin)->id)->only(['password']))->toBe(['password' => null])
        ->and(member(Role::Admin)->email_verified_at)->not->toBeNull();
});

it('takes no password beside GitHub', function () {
    config(['services.github' => ['client_id' => 'shop', 'client_secret' => 'secret', 'redirect' => null]]);
    ServesPanel::serve(Snippets::withoutPassword());

    expect(get('/admin/login')->inertiaProps())->not->toHaveKey('form');
    post('/admin/login', ['email' => member(Role::Staff)->email, 'password' => 'password'])->assertNotFound();
    assertGuest();
});

it('lets the groups of the company in, each with its role', function () {
    Schema::table('users', function (Blueprint $table): void {
        $table->string('password')->nullable()->change();
        $table->string('okta_id')->nullable()->unique();
    });
    config(['auth.providers.users.model' => Company\User::class, 'services' => require base_path('docs/app/Users/Company/config/services.php')]);
    config(['services.okta.client_id' => 'shop', 'services.okta.client_secret' => 'secret']);
    Gate::define('open-admin', fn (Company\User $user): bool => true);
    ServesPanel::serve(Snippets::companyLogin());
    $comes = function (string $id, string $email, mixed $groups, string $to): void {
        auth()->logout();
        Socialite::fake('okta', SocialUser::fake(['id' => $id, 'email' => $email, 'name' => 'Nina'])->setRaw(['email_verified' => $email !== 'typed@example.com', 'groups' => $groups]));
        get('/admin/auth/okta/callback')->assertRedirect($to);
    };

    foreach ([['finance'], [], null, 'shop-admins-of-another'] as $groups) {
        $comes('1', 'nina@example.com', $groups, '/admin/login');
    }
    $comes('1', 'typed@example.com', ['shop-staff'], '/admin/login');
    expect(Company\User::query()->whereNotNull('okta_id')->exists())->toBeFalse();

    travel(2)->minutes();
    $comes('1', 'Nina@example.com', ['shop-staff'], '/admin');
    $comes('1', 'nina@acme.example', ['shop-staff', 'shop-admins'], '/admin');
    expect(Company\User::query()->where('okta_id', '1')->sole()->only(['email', 'role', 'password']))
        ->toBe(['email' => 'nina@example.com', 'role' => Role::Admin, 'password' => null]);

    $staff = member(Role::Staff);
    $comes('2', $staff->email, ['shop-staff'], '/admin');
    $linked = Company\User::query()->where('okta_id', '2')->sole();
    expect($linked->id)->toBe($staff->id)->and($linked->password)->not->toBeNull();

    $unverified = member(Role::Admin);
    $unverified->forceFill(['email_verified_at' => null])->save();
    $comes('3', $unverified->email, ['shop-staff'], '/admin');
    $linked = Company\User::query()->where('okta_id', '3')->sole();
    expect($linked->id)->toBe($unverified->id)->and($linked->password)->toBeNull()->and($linked->email_verified_at)->not->toBeNull();

    $comes('4', $staff->email, ['shop-admins'], '/admin/login');
    expect(Company\User::query()->where('okta_id', '4')->exists())->toBeFalse()
        ->and(Company\User::query()->findOrFail($staff->id)->only(['okta_id', 'role']))->toBe(['okta_id' => '2', 'role' => Role::Staff]);
});

it('takes a password while the environment asks for it', function () {
    ServesPanel::serve(Company\AdminPanelProvider::class);
    expect(get('/admin/login')->inertiaProps())->not->toHaveKey('form');

    config(['app.admin_password_login' => true]);
    ServesPanel::serve(Company\AdminPanelProvider::class);
    expect(get('/admin/login')->inertiaProps())->toHaveKey('form');
});

it('names the buttons of the providers', function () {
    config(['services' => array_fill_keys(['google', 'gitlab'], ['client_id' => 'shop', 'client_secret' => 'secret', 'redirect' => null])]);
    ServesPanel::serve(Snippets::socialButtons());

    expect(get('/admin/login')->inertiaProps('socialProviders'))->toBe([
        ['label' => 'Shop account', 'name' => 'google', 'url' => 'http://localhost/admin/auth/google/redirect', 'icon' => 'key-round'],
        ['label' => 'GitLab', 'name' => 'gitlab', 'url' => 'http://localhost/admin/auth/gitlab/redirect'],
    ]);
    expect(get('/admin/auth/gitlab/redirect')->headers->get('Location'))->toContain('scope=read_user+read_api');
});

it('asks Google which account logs in', function () {
    config(['services.google' => ['client_id' => 'shop', 'client_secret' => 'secret', 'redirect' => null]]);
    ServesPanel::serve(Snippets::accountChooser());

    expect(get('/admin/auth/google/redirect')->headers->get('Location'))->toContain('prompt=select_account');
});

it('offers an admin to act as the staff of the team', function () {
    Team::serve();
    ServesPanel::signIn(Role::Admin);
    $list = get('/admin/team')->assertOk();
    $table = ['columns', 'recordActions'];

    expect(Arr::only(decoded($list->inertiaProps('resource.table')), $table))->toEqual(Arr::only(decoded(data_get(json_decode((string) file_get_contents(scene('users-and-access/impersonation/2'))), 'resource.table')), $table));
    $admin = User::factory()->create(['role' => Role::Admin]);
    postJson("/admin/team/{$admin->id}/actions/impersonate")->assertForbidden();
});

it('asks for the password again before it cancels an order', function (string $action) {
    Gate::policy(Order::class, OrderPolicy::class);
    /** @var class-string<HasDefinition<Model, *>> $action */
    app()->bind(OrderResource::class, fn (): Resource => ActionSampleResource::of($action));
    ServesPanel::serve(Snippets::passwordConfirmation()->resources([OrderResource::class, CustomerResource::class]));
    ServesPanel::signIn(Role::Staff);
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $cancel = "/admin/orders/{$order->number}/actions/cancel-order";

    postJson($cancel)->assertStatus(423);
    from('http://localhost/admin/orders')->post($cancel)->assertRedirect('/admin/confirm-password');
    post('/admin/confirm-password', ['password' => 'password'])->assertRedirect("http://localhost/admin/orders?action=cancel-order&record={$order->number}");
    travel(16)->minutes();
    postJson($cancel)->assertStatus(423);

    post('/admin/confirm-password', ['password' => 'password']);
    post($cancel)->assertInertiaFlash('toasts.0.title', "Order #{$order->number} cancelled.");
    expect($order->refresh()->status)->toBe(OrderStatus::Cancelled);
})->with([Profile\CancelOrder::class]);

it('deletes the account of a user who confirms their password', function () {
    ServesPanel::serve(Snippets::accountDeletion());
    ServesPanel::signIn(Role::Staff);
    $staff = member(Role::Staff);
    Event::fake([AccountDeleted::class]);

    from('http://localhost/admin/profile')->delete('/admin/profile')->assertRedirect('/admin/confirm-password');
    post('/admin/confirm-password', ['password' => 'password']);
    delete('/admin/profile')->assertRedirect('/admin/login');

    assertGuest();
    expect($staff->fresh())->toBeNull();
    Event::assertDispatched(fn (AccountDeleted $event): bool => $event->actor === $staff->id);
});

it('lets the staff leave, and sends an admin to another', function () {
    Gate::policy(User::class, Profile\UserPolicy::class);
    ServesPanel::serve(Snippets::accountDeletionFor());
    ServesPanel::signIn(Role::Staff);
    expect(get('/admin/profile')->inertiaProps('accountDeletion'))->not->toHaveKey('denial');

    ServesPanel::signIn(Role::Admin);
    expect(get('/admin/profile')->inertiaProps('accountDeletion.denial'))->toBe('Ask another admin to close your account.');
    delete('/admin/profile')->assertForbidden();
});

it('hands the orders of who leaves to an admin, or keeps the account', function () {
    ServesPanel::serve(Snippets::handOver());
    $staff = member(Role::Staff);
    $admin = member(Role::Admin);
    $order = Order::query()->firstOrFail();
    $order->forceFill(['user_id' => $staff->id])->save();
    ServesPanel::signIn(Role::Staff);
    post('/admin/confirm-password', ['password' => 'password']);

    User::query()->where('role', Role::Admin)->update(['role' => Role::Staff]);
    delete('/admin/profile')->assertNotFound();
    expect($staff->fresh())->not->toBeNull()->and($order->refresh()->user_id)->toBe($staff->id);

    User::query()->whereKey($admin->id)->update(['role' => Role::Admin]);
    delete('/admin/profile')->assertRedirect('/admin/login');
    expect($staff->fresh())->toBeNull()->and($order->refresh()->user_id)->toBe($admin->id);
});

it('offers the factors of the panel', function (Closure $panel, string $id, array $expected) {
    Gate::define('report-lost-fob', fn (User $user): bool => $user->key_fob_serial !== null);
    ServesPanel::serve($panel());
    ServesPanel::signIn(Role::Staff);
    post('/admin/confirm-password', ['password' => 'password'])->assertRedirect();

    $factors = decoded(get($id === 'required' ? '/admin/multi-factor-authentication/set-up' : '/admin/profile')->assertOk()->inertiaProps('multiFactorAuthentication'));
    expect(array_keys($factors))->toContain(...$expected);
})->with([
    [fn (): Panel => Factors\Snippets::app(), 'turn-on', ['app']],
    [fn (): Panel => Factors\Snippets::required(), 'required', ['app']],
    [fn (): Panel => Factors\Snippets::brandName(), 'brand-name', ['app']],
    [fn (): Panel => Factors\Snippets::recoveryCodes(), '4', ['app']],
    [fn (): Panel => Factors\Snippets::keptCodes(), 'kept', ['app']],
    [fn (): Panel => Factors\Snippets::email(), 'code-expiry', ['email']],
    [fn (): Panel => Factors\Snippets::passkeys(), 'passkeys', ['passkeys']],
    [fn (): Panel => Factors\Snippets::keyFobs(), 'provider', ['app']],
]);

it('requires a second factor of the admins', function () {
    Gate::define('require-second-factor', fn (User $user): bool => $user->isAdmin());
    ServesPanel::serve(Factors\Snippets::requiredForAdmins());
    ServesPanel::signIn(Role::Admin);
    get('/admin/profile')->assertRedirect('/admin/multi-factor-authentication/set-up');

    ServesPanel::signIn(Role::Staff);
    get('/admin/profile')->assertOk();
});

it('offers a login with a passkey', function () {
    ServesPanel::serve(Factors\Snippets::passkeyLogin());

    expect(get('/admin/login')->assertOk()->inertiaProps('passkeyLoginUrl'))->toBe(url('/admin/login/passkey'));
});

it('logs the staff in with the code of their fob, which they report as lost', function () {
    Http::fake(['fobs.example.com/verify' => Http::response(), 'fobs.example.com/replace' => Http::response()]);
    Gate::define('report-lost-fob', fn (User $user): bool => $user->key_fob_serial !== null);
    ServesPanel::serve(Factors\Snippets::keyFobs());
    $staff = member(Role::Staff);
    $staff->forceFill(['key_fob_serial' => 'KF-1042'])->save();

    post('/admin/login', ['email' => $staff->email, 'password' => 'password'])->assertRedirect('/admin/multi-factor-authentication/challenge');
    post('/admin/multi-factor-authentication/challenge', ['provider' => 'key-fob', 'code' => '123456'])->assertRedirect('/admin');
    Http::assertSent(fn (Request $request): bool => $request['user'] === $staff->email && $request['code'] === '123456');

    (new Factors\ReportLostFob)->handle();
    Http::assertSent(fn (Request $request): bool => $request->url() === 'https://fobs.example.com/replace');
});

it('logs a user who lost their phone in with their password alone', function () {
    ServesPanel::serve(Factors\Snippets::email());
    $staff = member(Role::Staff);
    $staff->forceFill(['has_email_authentication' => true])->save();

    (new Factors\ResetSecondFactors)->handle($staff);

    post('/admin/login', ['email' => $staff->email, 'password' => 'password'])->assertRedirect('/admin');
});
