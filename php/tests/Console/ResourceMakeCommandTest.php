<?php

declare(strict_types=1);

use App\Models\Article;
use App\Models\User;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Resource;
use Halogen\Tests\Console\ScratchTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Gate;
use Symfony\Component\Process\Process;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\postJson;

uses(ScratchTestCase::class);

it('writes the fields, the columns and the filters of the model\'s table', function () {
    ScratchTestCase::command('make:halogen-resource', ['model' => 'Article'])
        ->expectsOutputToContain('[pinned] is left out: cast it to \'boolean\' in the model.')
        ->expectsOutputToContain('[tags] is left out')
        ->expectsOutputToContain('[token] is left out: the model hides it.')
        ->expectsOutputToContain('[notes] is left out: the model encrypts it.')
        ->expectsOutputToContain('[source_type] is left out: the polymorphic relation source() keeps it.')
        ->expectsOutputToContain('[reviewed_at] is left out: cast it to \'datetime\' in the model.')
        ->expectsOutputToContain('Add [App\Admin\ArticleResource::class]')
        ->expectsOutputToContain('ArticlePolicy denies everything')
        ->assertSuccessful();

    expect(ScratchTestCase::source('Admin/ArticleResource.php'))->toBe(File::get(dirname(__DIR__).'/Fixtures/Scratch/ArticleResource.stub'))
        ->and(File::exists(app_path('Policies/ArticlePolicy.php')))->toBeTrue();
});

it('sets a password that the model hashes, and offers the cases of an enum', function () {
    ScratchTestCase::command('make:halogen-resource', ['model' => 'User', '--panel' => 'back-office'])->assertSuccessful();

    expect(ScratchTestCase::source('BackOffice/UserResource.php'))
        ->toContain('namespace App\BackOffice;', 'TextInput::make($user->password)->password()->requiredOn(Operation::Create),', 'Select::enum($user->role)->required(),', 'TextColumn::make($user->role)->badge()->sortable(),')
        ->toContain('SelectFilter::enum($user->role),', 'TernaryFilter::make($user->is_admin),')
        ->toContain('TextInput::make($user->email)->email()->required()->unique(),')
        ->not()->toContain('DateTimePicker');
});

it('writes code that analysis accepts', function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class])->assertSuccessful();
    foreach (['Article', 'User', 'Form'] as $model) {
        ScratchTestCase::command('make:halogen-resource', ['model' => $model])->assertSuccessful();
        ScratchTestCase::command('make:halogen-exporter', ['model' => $model, '--generate' => true, '--xlsx' => true])->assertSuccessful();
        ScratchTestCase::command('make:halogen-importer', ['model' => $model])->assertSuccessful();
        ScratchTestCase::command('make:halogen-action', ['name' => "Mark{$model}", '--model' => $model])->assertSuccessful();
        ScratchTestCase::command('make:halogen-action', ['name' => "Note{$model}", '--model' => $model, '--input' => true])->assertSuccessful();
        ScratchTestCase::command('make:halogen-action', ['name' => "Mark{$model}s", '--model' => $model, '--bulk' => true, '--input' => true])->assertSuccessful();
    }
    foreach (['articles', 'bookmarks'] as $relation) {
        ScratchTestCase::command('make:halogen-relation-manager', ['model' => 'User', 'relation' => $relation])->assertSuccessful();
    }
    ScratchTestCase::command('make:halogen-page', ['name' => 'Profile', '--profile' => true])->assertSuccessful();
    ScratchTestCase::command('make:halogen-page', ['name' => 'SignUp', '--registration' => true])->assertSuccessful();
    $root = dirname(__DIR__, 2);
    File::put(base_path('autoload.php'), "<?php\n\n(require '{$root}/vendor/autoload.php')->addPsr4('App\\\\', __DIR__.'/app');\n");
    File::put(base_path('phpstan.neon'), "includes:\n    - {$root}/extension.neon\nparameters:\n    level: max\n    parseModelCastsMethod: true\n    paths: [app/Admin, app/Providers]\n    tmpDir: storage/phpstan\n    databaseMigrationsPath: [{$root}/tests/Fixtures/Scratch/migrations]\n");
    $process = new Process(
        [PHP_BINARY, "{$root}/vendor/bin/phpstan", 'analyse', '--configuration='.base_path('phpstan.neon'), '--autoload-file='.base_path('autoload.php'), '--error-format=raw', '--no-progress', '--memory-limit=1G'],
        base_path(),
        timeout: 300,
    );
    $process->run();

    expect($process->getExitCode())->toBe(0, $process->getOutput().$process->getErrorOutput());
});

it('writes a resource that the panel serves', function () {
    /** @var ScratchTestCase $this */
    ScratchTestCase::command('make:halogen-resource', ['model' => 'Article'])->assertSuccessful();
    ScratchTestCase::command('make:halogen-resource', ['model' => 'User'])->assertSuccessful();
    Gate::before(fn (): Response => Response::allow());
    app()->register(new class(app()) extends PanelProvider
    {
        public function panel(): Panel
        {
            return Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->resources([
                ScratchTestCase::written('App\Admin\ArticleResource', Resource::class),
                ScratchTestCase::written('App\Admin\UserResource', Resource::class),
            ]);
        }
    });
    $this->assertPanelBoots();

    $user = User::query()->forceCreate(['name' => 'Ada Lovelace', 'email' => 'ada@example.com', 'password' => 'secret-password']);
    actingAs($user);
    postJson('/admin/articles', [
        'author_id' => $user->getKey(), 'title' => 'Rust in production', 'slug' => 'rust', 'body' => 'It runs.', 'status' => 'draft', 'words' => 2,
    ])->assertRedirect('/admin/articles/1/edit');
    get('/admin/articles/1/edit')->assertOk();
    get('/admin/articles?'.http_build_query(['search' => 'rust', 'sort' => '-title', 'filter' => ['featured' => 1, 'author' => $user->getKey()]]))->assertOk()->assertSee('Rust in production');
    get('/admin/articles?filter[featured]=0')->assertOk()->assertDontSee('Rust in production');
    expect(Article::query()->sole()->getAttributes())->toMatchArray(['subtitle' => null, 'featured' => 1, 'words' => 2]);
});

it('keeps a model\'s name apart from a builder\'s', function () {
    ScratchTestCase::command('make:halogen-resource', ['model' => 'Form'])->assertSuccessful();

    expect(File::get(app_path('Admin/FormResource.php')))->toContain('protected string $model = \App\Models\Form::class;')->not()->toContain('use App\Models\Form;');
});

it('leaves a resource that exists alone, unless forced', function () {
    ScratchTestCase::command('make:halogen-resource', ['model' => 'Form'])->assertSuccessful();
    File::put(app_path('Admin/FormResource.php'), 'mine');

    ScratchTestCase::command('make:halogen-resource', ['model' => 'Form'])->expectsOutputToContain('Resource already exists.');
    expect(File::get(app_path('Admin/FormResource.php')))->toBe('mine');
    ScratchTestCase::command('make:halogen-resource', ['model' => 'Form', '--force' => true])->assertSuccessful();
    expect(File::get(app_path('Admin/FormResource.php')))->not->toBe('mine');
});

it('asks for the model, and refuses what is none', function () {
    ScratchTestCase::command('make:halogen-resource')->expectsQuestion('Which model does the resource manage?', 'Role')
        ->expectsOutputToContain('[App\Models\Role] is no Eloquent model.');
    expect(File::exists(app_path('Admin')))->toBeFalse();
});
