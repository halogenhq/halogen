<?php

declare(strict_types=1);

use App\Models\Role;
use App\Models\User;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Panels;
use Halogen\Tests\Console\ScratchTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\MigratedTables;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Hash;
use Illuminate\Support\Facades\Schema;

uses(ScratchTestCase::class);

function openPanelTo(Closure $rule, string $login = 'email'): void
{
    Gate::define('open-admin', $rule);
    app()->register(new class(app(), $login) extends PanelProvider
    {
        public function __construct(Application $app, private readonly string $login)
        {
            parent::__construct($app);
        }

        public function panel(): Panel
        {
            return Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->loginField($this->login);
        }
    });
}

it('asks for the user, with the password hidden, and for the columns that a panel\'s access reads', function () {
    openPanelTo(fn (User $user): bool => $user->getAttribute('role') === Role::ChiefEditor && $user->getAttribute('is_admin') === true);

    ScratchTestCase::command('make:halogen-user')
        ->expectsQuestion('What is the user\'s name?', 'Ada Lovelace')
        ->expectsQuestion('What is the user\'s email address?', 'ada@example.com')
        ->expectsQuestion('What is the user\'s password?', 'secret-password')
        ->expectsQuestion('What is the user\'s role?', 'chief-editor')
        ->expectsConfirmation('Is the user admin?', 'yes')
        ->doesntExpectOutputToContain('history')
        ->expectsOutputToContain('User [ada@example.com] created.')
        ->expectsOutputToContain('Log in at http://localhost:8000/admin')
        ->assertSuccessful();

    $user = User::query()->sole();
    expect($user->only('name', 'email', 'role', 'is_admin', 'email_verified_at'))->toBe([
        'name' => 'Ada Lovelace', 'email' => 'ada@example.com', 'role' => Role::ChiefEditor, 'is_admin' => true, 'email_verified_at' => null,
    ])->and(Hash::check('secret-password', $user->getAuthPassword()))->toBeTrue();
});

it('takes the user from its options, and says where the password stays', function () {
    config(['app.url' => 'https://ann:secret@example.com/shop?theme=dark']);
    openPanelTo(fn (User $user): bool => $user->getAttribute('role') === Role::ChiefEditor);

    ScratchTestCase::command('make:halogen-user', [
        '--name' => 'Ada', '--email' => 'ada@example.com', '--password' => 'secret-password', '--set' => ['role=chief-editor', 'is_admin=false'], '--verified' => true, '--no-interaction' => true,
    ])->expectsOutputToContain('Your shell keeps --password in its history')->expectsOutputToContain('Log in at https://example.com/shop/admin')->doesntExpectOutputToContain('secret-password')->assertSuccessful();

    expect(User::query()->sole()->getAttribute('email_verified_at'))->not->toBeNull();
});

it('asks for the column that the panel\'s users log in with', function () {
    MigratedTables::$paths = [];
    Schema::table('users', fn (Blueprint $table) => $table->string('username')->nullable());
    openPanelTo(fn (): bool => true, 'username');
    $options = ['--name' => 'Ada', '--email' => 'ada@example.com', '--password' => 'secret-password', '--no-interaction' => true];

    ScratchTestCase::command('make:halogen-user', $options)->expectsOutputToContain('The username field is required.')->assertFailed();
    ScratchTestCase::command('make:halogen-user', [...$options, '--set' => ['username=ada']])->assertSuccessful();
    expect(User::query()->sole()->getAttribute('username'))->toBe('ada');
});

it('creates no user whom no panel lets in, unless forced', function () {
    openPanelTo(fn (User $user): bool => $user->getAttribute('is_admin') === true);
    $options = ['--name' => 'Ada', '--email' => 'ada@example.com', '--password' => 'secret-password', '--no-interaction' => true];

    ScratchTestCase::command('make:halogen-user', $options)->expectsOutputToContain('No panel lets this user in')->assertFailed();
    expect(User::query()->count())->toBe(0);
    ScratchTestCase::command('make:halogen-user', [...$options, '--force' => true])->doesntExpectOutputToContain('Log in at')->assertSuccessful();
    expect(User::query()->count())->toBe(1);
});

it('refuses what the application\'s rules refuse', function (string $option, mixed $value, string $message) {
    openPanelTo(fn (): bool => true);
    User::query()->forceCreate(['name' => 'Ada', 'email' => 'ada@example.com', 'password' => 'secret-password']);

    ScratchTestCase::command('make:halogen-user', ['--name' => 'Grace', '--email' => 'grace@example.com', '--password' => 'secret-password', '--no-interaction' => true, $option => $value])
        ->expectsOutputToContain($message)->assertFailed();
    expect(User::query()->count())->toBe(1);
})->with([
    ['--email', 'ada@example.com', 'The email has already been taken.'],
    ['--email', 'ada', 'valid email address'],
    ['--password', 'short', 'at least 8 characters'],
    ['--password', null, 'The password field is required.'],
    ['--set', ['rank=1'], '--set takes a column'],
    ['--set', ['password=plain'], '--set takes a column'],
]);

it('names the first panel that lets the user in', function () {
    openPanelTo(fn (): bool => false);
    Gate::define('open-desk', fn (): bool => true);
    app(Panels::class)->add(Panel::make('desk')->renderer(PlainRenderer::class)->accessFor('open-desk')->definition());

    ScratchTestCase::command('make:halogen-user', ['--name' => 'Ada', '--email' => 'ada@example.com', '--password' => 'secret-password', '--no-interaction' => true])
        ->expectsOutputToContain('Log in at http://localhost:8000/desk')
        ->assertSuccessful();
});

it('says what to run before it asks anything, where the users have no table', function () {
    MigratedTables::$paths = [];
    Schema::rename('users', 'former_users');
    openPanelTo(fn (): bool => true);

    ScratchTestCase::command('make:halogen-user')->expectsOutputToContain('The database has no [users] table. Run [php artisan migrate] first.')->assertFailed();
});

it('needs a panel', function () {
    ScratchTestCase::command('make:halogen-user')->expectsOutputToContain('halogen:install')->assertFailed();
});
