<?php

declare(strict_types=1);

use App\Models\Article;
use App\Models\Form;
use App\Models\User;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Panels;
use Halogen\Resource;
use Halogen\Tests\Console\ScratchTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;
use Symfony\Component\Process\Process;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\postJson;

uses(ScratchTestCase::class);

it('writes the fields, the columns and the filters of the model\'s table', function () {
    ScratchTestCase::panelOf('admin', User::class);
    ScratchTestCase::command('make:halogen-resource', ['model' => 'Article', '--no-interaction' => true])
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

it('takes the key of a model that the panel has no resource of, and names what gives it one', function () {
    /** @var ScratchTestCase $this */
    ScratchTestCase::model('Essay', 'articles', "    /** @return \Illuminate\Database\Eloquent\Relations\BelongsTo<User, \$this> */\n    public function author(): \Illuminate\Database\Eloquent\Relations\BelongsTo\n    {\n        return \$this->belongsTo(User::class);\n    }\n");
    ScratchTestCase::command('make:halogen-resource', ['model' => 'Essay', '--no-interaction' => true])
        ->expectsOutputToContain('Run [php artisan make:halogen-resource User], then write [Select::relationship($essay->author->name)] in its place and [SelectFilter::relationship($essay->author->name)] among the filters.')
        ->assertSuccessful();
    expect(ScratchTestCase::source('Admin/EssayResource.php'))
        ->toContain('TextInput::make($essay->author_id)->integer()->required(),', 'TextColumn::relationship($essay->author->name),')
        ->not()->toContain('Select::relationship', 'SelectFilter::relationship');

    app(Panels::class)->add(Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open')->resources([ScratchTestCase::written('App\Admin\EssayResource', Resource::class)])->definition());
    $this->assertPanelBoots();
});

it('leaves the panel to find what it discovers, and opens a policy to whoever opens the panel once asked', function () {
    /** @var ScratchTestCase $this */
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class])->assertSuccessful();
    app()->register(ScratchTestCase::written('App\Providers\AdminPanelProvider', ServiceProvider::class));
    $choices = ['nobody' => 'Nobody, until you write the policy', 'panel' => 'Everyone who may open the panel'];
    ScratchTestCase::command('make:halogen-resource', ['model' => 'Article'])
        ->expectsChoice('Who may view, create, update and delete articles?', 'panel', $choices)
        ->expectsOutputToContain('Policy [app/Policies/ArticlePolicy.php] created successfully.')
        ->doesntExpectOutputToContain('resources()')
        ->assertSuccessful();
    ScratchTestCase::command('make:halogen-resource', ['model' => 'Form'])
        ->expectsChoice('Who may view, create, update and delete forms?', 'nobody', $choices)
        ->expectsOutputToContain('FormPolicy denies everything')
        ->assertSuccessful();
    ScratchTestCase::command('make:halogen-page', ['name' => 'Status'])->doesntExpectOutputToContain('pages()')->assertSuccessful();

    expect(File::get(app_path('Policies/ArticlePolicy.php')))->toContain("use App\Models\Article;\nuse App\Models\User;\n", "public function update(User \$user, Article \$article): bool\n    {\n        return Gate::forUser(\$user)->allows('open-admin');");
    $panel = (new (ScratchTestCase::written('App\Providers\AdminPanelProvider', PanelProvider::class))(app()))->panel()->definition();
    expect($panel->resources)->toBe(['App\Admin\ArticleResource', 'App\Admin\FormResource'])->and($panel->pages)->toBe(['App\Admin\Pages\StatusPage']);
    ScratchTestCase::command('halogen:cache')->assertSuccessful();
    expect(require base_path('bootstrap/cache/halogen-discovered.php'))->toBe(['app/Admin' => ['App\Admin\ArticleResource', 'App\Admin\FormResource', 'App\Admin\Pages\StatusPage']]);
    $user = User::query()->forceCreate(['name' => 'Ada Lovelace', 'email' => 'ada@example.com', 'password' => 'secret-password']);
    expect(Gate::forUser($user)->allows('create', Article::class))->toBeTrue()->and(Gate::forUser($user)->allows('viewAny', Form::class))->toBeFalse();
});

it('names a policy of the users themselves', function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class])->assertSuccessful();
    app()->register(ScratchTestCase::written('App\Providers\AdminPanelProvider', ServiceProvider::class));
    ScratchTestCase::command('make:halogen-resource', ['model' => 'User'])
        ->expectsChoice('Who may view, create, update and delete users?', 'panel', ['nobody' => 'Nobody, until you write the policy', 'panel' => 'Everyone who may open the panel'])
        ->assertSuccessful();

    expect(File::get(app_path('Policies/UserPolicy.php')))->toContain("use App\Models\User;\nuse Illuminate\Support\Facades\Gate;", 'public function delete(User $user, User $model): bool');
});

it('sets a password that the model hashes, and offers the cases of an enum', function () {
    ScratchTestCase::command('make:halogen-resource', ['model' => 'User', '--panel' => 'back-office', '--no-interaction' => true])->assertSuccessful();

    expect(ScratchTestCase::source('BackOffice/UserResource.php'))
        ->toContain('namespace App\BackOffice;', 'TextInput::make($user->password)->password()->requiredOn(Operation::Create),', 'Select::enum($user->role)->required(),', 'TextColumn::enum($user->role)->badge()->sortable(),')
        ->toContain('SelectFilter::enum($user->role),', 'TernaryFilter::make($user->is_admin),')
        ->toContain('TextInput::make($user->email)->email()->required()->unique(),')
        ->not()->toContain('DateTimePicker');
});

it('writes code that analysis accepts', function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class])->assertSuccessful();
    app()->register(ScratchTestCase::written('App\Providers\AdminPanelProvider', ServiceProvider::class));
    foreach (['User', 'Article', 'Form'] as $model) {
        ScratchTestCase::command('make:halogen-resource', ['model' => $model, '--no-interaction' => true])->assertSuccessful();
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
    ScratchTestCase::panelOf('back-office', User::class);
    ScratchTestCase::command('make:halogen-resource', ['model' => 'Article', '--panel' => 'back-office', '--no-interaction' => true])->assertSuccessful();
    Gate::before(fn (): Response => Response::allow());
    app()->register(new class(app()) extends PanelProvider
    {
        public function panel(): Panel
        {
            return Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->resources([
                ScratchTestCase::written('App\BackOffice\ArticleResource', Resource::class),
                ScratchTestCase::written('App\BackOffice\UserResource', Resource::class),
            ]);
        }
    });
    $this->assertPanelBoots();

    $user = User::query()->forceCreate(['name' => 'Ada Lovelace', 'email' => 'ada@example.com', 'password' => 'secret-password']);
    actingAs($user);
    postJson('/admin/articles', [
        'author_id' => $user->getKey(), 'editor_id' => '', 'form_id' => '', 'title' => 'Rust in production', 'slug' => 'rust', 'body' => 'It runs.', 'status' => 'draft', 'words' => 2,
    ])->assertRedirect('/admin/articles/1/edit');
    $fields = array_column((array) $this->panel('admin')->get('articles/1/edit')->prop('resource.form.components'), null, 'name');
    expect($fields['editor_id'])->toMatchArray(['required' => false, 'nullable' => true])->and($fields['author_id'])->toMatchArray(['required' => true]);
    get('/admin/articles?'.http_build_query(['search' => 'rust', 'sort' => '-title', 'filter' => ['featured' => 1, 'author' => $user->getKey()]]))->assertOk()->assertSee('Rust in production');
    get('/admin/articles?filter[featured]=0')->assertOk()->assertDontSee('Rust in production');
    expect(Article::query()->sole()->getAttributes())->toMatchArray(['editor_id' => null, 'form_id' => null, 'subtitle' => null, 'featured' => 1, 'words' => 2]);
    expect($this->panel('admin')->globalSearch('rust')[0]->results[0]->title)->toBe('Rust in production');
});

it('keeps a model\'s name apart from a builder\'s', function () {
    ScratchTestCase::command('make:halogen-resource', ['model' => 'Form', '--no-interaction' => true])->assertSuccessful();

    expect(File::get(app_path('Admin/FormResource.php')))->toContain('extends \Halogen\Resource<\App\Models\Form>')->not()->toContain('use App\Models\Form;', '$model', 'globalSearch');
});

it('searches a title that the database holds as text alone', function () {
    ScratchTestCase::command('make:halogen-resource', ['model' => 'Chapter', '--no-interaction' => true])->assertSuccessful();

    expect(ScratchTestCase::source('Admin/ChapterResource.php'))->toContain('return $chapter->title;')->not()->toContain('globalSearch');
});

it('leaves a resource that exists alone, unless forced', function () {
    ScratchTestCase::command('make:halogen-resource', ['model' => 'Form', '--no-interaction' => true])->assertSuccessful();
    File::put(app_path('Admin/FormResource.php'), 'mine');

    ScratchTestCase::command('make:halogen-resource', ['model' => 'Form', '--no-interaction' => true])->expectsOutputToContain('Resource already exists.');
    expect(File::get(app_path('Admin/FormResource.php')))->toBe('mine');
    ScratchTestCase::command('make:halogen-resource', ['model' => 'Form', '--force' => true, '--no-interaction' => true])->assertSuccessful();
    expect(File::get(app_path('Admin/FormResource.php')))->not->toBe('mine');
});

it('asks for the model, and refuses what is none', function () {
    ScratchTestCase::command('make:halogen-resource')->expectsQuestion('Which model does the resource manage?', 'Role')
        ->expectsOutputToContain('[App\Models\Role] is no Eloquent model.');
    expect(File::exists(app_path('Admin')))->toBeFalse();
});
