<?php

declare(strict_types=1);

use Halogen\Dashboard;
use Halogen\Panel;
use Halogen\Panels;
use Halogen\Resource;
use Halogen\Tests\Console\ScratchTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\StatsOverviewWidget;
use Illuminate\Support\Facades\File;

uses(ScratchTestCase::class);

/** @param class-string<Dashboard> ...$pages */
function listArticles(string ...$pages): void
{
    File::ensureDirectoryExists(app_path('Admin'));
    File::copy(__DIR__.'/../Fixtures/Scratch/ArticleResource.stub', app_path('Admin/ArticleResource.php'));
    app(Panels::class)->add(Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open')->resources([ScratchTestCase::written('App\Admin\ArticleResource', Resource::class)])->pages(array_values($pages))->definition());
}

it('writes figures, a chart and a table over a model of the application', function () {
    ScratchTestCase::command('make:halogen-widget', ['name' => 'NewsroomOverview', '--model' => ['Article']])->expectsOutputToContain('Add [App\Admin\Widgets\NewsroomOverview::make()->columnSpan(1)] to the widgets()')->assertSuccessful();
    ScratchTestCase::command('make:halogen-widget', ['name' => 'ArticlesPerDay', '--chart' => true, '--model' => ['Article']])->assertSuccessful();
    listArticles();
    ScratchTestCase::command('make:halogen-widget', ['name' => 'LatestArticles', '--table' => true, '--model' => ['Article']])->assertSuccessful();

    expect(File::get(app_path('Admin/Widgets/NewsroomOverview.php')))->toBe(<<<'PHP'
        <?php

        namespace App\Admin\Widgets;

        use App\Models\Article;
        use Halogen\Widgets\Context;
        use Halogen\Widgets\Stat;
        use Halogen\Widgets\StatsOverview;
        use Halogen\Widgets\StatsOverviewWidget;

        class NewsroomOverview extends StatsOverviewWidget
        {
            public function content(Context $context): StatsOverview
            {
                return StatsOverview::make([
                    Stat::count(__('Articles'), $context->scope(Article::query())),
                ]);
            }
        }

        PHP)
        ->and(File::get(app_path('Admin/Widgets/ArticlesPerDay.php')))->toContain('extends ChartWidget', "return __('Articles per day');", '$columns = new Columns(Article::class);', '$days = Trend::of($context->scope(Article::query()), $columns->created_at)->last(30)->count();', "Chart::line()->trend(__('Articles'), \$days)")
        ->and(File::get(app_path('Admin/Widgets/LatestArticles.php')))->toContain('/** @extends TableWidget<Article> */', 'use App\Admin\ArticleResource;', 'protected string $resource = ArticleResource::class;', "return __('Latest articles');", 'return $table->defaultSort($columns->created_at, SortDirection::Descending)->withoutSearch()->limit(5);');
    foreach (['NewsroomOverview', 'ArticlesPerDay', 'LatestArticles'] as $widget) {
        expect("App\\Admin\\Widgets\\{$widget}")->toHaveMethod('content');
    }
});

it('counts several models side by side', function () {
    ScratchTestCase::command('make:halogen-widget', ['name' => 'Totals', '--model' => ['Article', 'User', 'Article']])->expectsOutputToContain('Add [App\Admin\Widgets\Totals::class]')->assertSuccessful();

    expect(File::get(app_path('Admin/Widgets/Totals.php')))->toContain(
        "use App\Models\Article;\nuse App\Models\User;\nuse Halogen\Widgets\Context;",
        "Stat::count(__('Articles'), \$context->scope(Article::query())),\n            Stat::count(__('Users'), \$context->scope(User::query())),",
    );
    ScratchTestCase::command('make:halogen-widget', ['name' => 'Both', '--chart' => true, '--model' => ['Article', 'User']])->expectsOutputToContain('one model');
    expect(File::exists(app_path('Admin/Widgets/Both.php')))->toBeFalse();
});

it('is for the users who may list the records', function () {
    listArticles();
    ScratchTestCase::command('make:halogen-widget', ['name' => 'Totals', '--model' => ['Article', 'User']])->assertSuccessful();
    ScratchTestCase::command('make:halogen-widget', ['name' => 'ArticlesPerDay', '--chart' => true, '--model' => ['Article']])
        ->expectsOutputToContain("Add [App\\Admin\\Widgets\\ArticlesPerDay::make()->visibleFor('viewAny', App\\Models\\Article::class)]")->assertSuccessful();

    expect(File::get(app_path('Admin/Widgets/Totals.php')))->toContain(
        "...(Gate::allows('viewAny', Article::class) ? [Stat::count(__('Articles'), \$context->scope(Article::query()))] : []),\n            Stat::count(__('Users'), \$context->scope(User::query())),",
    )->and('App\Admin\Widgets\Totals')->toHaveMethod('content');
});

it('calls a model by its full name beside a class of the same name', function () {
    foreach (['Stat', 'Order'] as $model) {
        File::put(app_path("Models/{$model}.php"), "<?php\n\nnamespace App\\Models;\n\nclass {$model} extends \\Illuminate\\Database\\Eloquent\\Model {}\n");
    }
    ScratchTestCase::command('make:halogen-widget', ['name' => 'Order', '--model' => ['Stat', 'Order', 'User']])->assertSuccessful();

    expect(File::get(app_path('Admin/Widgets/Order.php')))
        ->toContain('$context->scope(\App\Models\Stat::query())', '$context->scope(\App\Models\Order::query())', '$context->scope(User::query())')
        ->not()->toContain('use App\Models\Stat;')->not()->toContain('use App\Models\Order;')
        ->and('App\Admin\Widgets\Order')->toHaveMethod('content');
});

it('reads a column whose name is no property, and calls records the latest by their creation alone', function () {
    File::ensureDirectoryExists(app_path('Admin'));
    $panel = Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open');
    foreach (['Visit' => "const CREATED_AT = 'created-at';", 'Tag' => 'public $timestamps = false;'] as $model => $body) {
        File::put(app_path("Models/{$model}.php"), "<?php\n\nnamespace App\\Models;\n\nclass {$model} extends \\Illuminate\\Database\\Eloquent\\Model\n{\n    {$body}\n}\n");
        File::put(app_path("Admin/{$model}Resource.php"), str_replace(['ArticleResource', 'App\Models\Article', '<Article>'], ["{$model}Resource", "App\\Models\\{$model}", "<{$model}>"], File::get(__DIR__.'/../Fixtures/Scratch/ArticleResource.stub')));
    }
    app(Panels::class)->add($panel->resources([ScratchTestCase::written('App\Admin\VisitResource', Resource::class), ScratchTestCase::written('App\Admin\TagResource', Resource::class)])->definition());
    foreach (['Visit', 'Tag'] as $model) {
        ScratchTestCase::command('make:halogen-widget', ['name' => "{$model}List", '--table' => true, '--model' => [$model]])->assertSuccessful();
    }
    ScratchTestCase::command('make:halogen-widget', ['name' => 'VisitsPerDay', '--chart' => true, '--model' => ['Visit']])->assertSuccessful();

    expect(File::get(app_path('Admin/Widgets/VisitList.php')))->toContain("return __('Latest visits');", "return \$table->defaultSort(\$columns->{'created-at'}, SortDirection::Descending)->withoutSearch()->limit(5);")
        ->and(File::get(app_path('Admin/Widgets/VisitsPerDay.php')))->toContain("\$columns->{'created-at'})->last(30)")
        ->and(File::get(app_path('Admin/Widgets/TagList.php')))->toContain("return __('Tags');", 'return $table->withoutSearch()->limit(5);')->not()->toContain('SortDirection')
        ->and('App\Admin\Widgets\VisitsPerDay')->toHaveMethod('content')
        ->and('App\Admin\Widgets\VisitList')->toHaveMethod('content');
});

it('starts without data, rather than with invented figures', function () {
    ScratchTestCase::command('make:halogen-widget', ['name' => 'Overview'])->assertSuccessful();
    ScratchTestCase::command('make:halogen-widget', ['name' => 'Sales', '--chart' => true])->assertSuccessful();

    $overview = new (ScratchTestCase::written('App\Admin\Widgets\Overview', StatsOverviewWidget::class));
    $chart = new (ScratchTestCase::written('App\Admin\Widgets\Sales', ChartWidget::class));
    $empty = ['heading' => 'No data yet'];
    expect(json_decode((string) json_encode($overview->content(new Context)->toSchema()), associative: true))->toMatchArray(['stats' => [], 'emptyState' => $empty])
        ->and(json_decode((string) json_encode($chart->content(new Context)->toSchema()), associative: true))->toMatchArray(['labels' => [], 'datasets' => [], 'emptyState' => $empty]);
});

it('writes a widget that a custom element draws', function () {
    ScratchTestCase::command('make:halogen-widget', ['name' => 'NextMeetup', '--element' => true])->expectsOutputToContain("->components(['NextMeetup'])")->assertSuccessful();

    expect(File::get(app_path('Admin/Widgets/NextMeetup.php')))->toContain('extends CustomWidget', "return 'NextMeetup';")
        ->and(File::get(public_path('halogen/components/next-meetup.js')))->toContain("customElements.define('app-next-meetup', NextMeetup);")->not()->toContain('{{')
        ->and('App\Admin\Widgets\NextMeetup')->toHaveMethod('component');
});

it('refuses two kinds, and a table of no model or of one without a resource', function () {
    listArticles();
    ScratchTestCase::command('make:halogen-widget', ['name' => 'Both', '--chart' => true, '--table' => true])->expectsOutputToContain('pass one of --chart and --table');
    ScratchTestCase::command('make:halogen-widget', ['name' => 'Latest', '--table' => true])->expectsOutputToContain('name it with --model');
    ScratchTestCase::command('make:halogen-widget', ['name' => 'Latest', '--table' => true, '--model' => ['Article', 'User']])->expectsOutputToContain('one model');
    ScratchTestCase::command('make:halogen-widget', ['name' => 'Latest', '--table' => true, '--model' => ['User']])->expectsOutputToContain('The panel has no resource of [App\Models\User]. Run [php artisan make:halogen-resource User] first.');
    ScratchTestCase::command('make:halogen-widget', ['name' => 'Latest', '--table' => true, '--model' => ['Article'], '--resource' => 'Nothing'])->expectsOutputToContain('The panel has no resource [Nothing] of [App\Models\Article].');

    expect(File::exists(app_path('Admin/Widgets')))->toBeFalse();
});

it('lists the resource that the command names, where the model has two', function () {
    listArticles();
    File::put(app_path('Admin/DraftResource.php'), str_replace("class ArticleResource extends Resource\n{", "#[\Halogen\Attributes\Slug('drafts')]\nclass DraftResource extends Resource\n{\n    protected string \$model = Article::class;\n", File::get(app_path('Admin/ArticleResource.php'))));
    $resources = [ScratchTestCase::written('App\Admin\ArticleResource', Resource::class), ScratchTestCase::written('App\Admin\DraftResource', Resource::class)];
    app(Panels::class)->add(Panel::make('back-office')->renderer(PlainRenderer::class)->accessFor('open')->resources($resources)->definition());
    $command = ['name' => 'Drafts', '--table' => true, '--model' => ['Article'], '--panel' => 'back-office'];

    ScratchTestCase::command('make:halogen-widget', $command)->expectsOutputToContain('[App\Models\Article] has several resources: name one with --resource, [ArticleResource] or [DraftResource].');
    ScratchTestCase::command('make:halogen-widget', [...$command, '--resource' => 'DraftResource'])->assertSuccessful();

    expect(File::get(app_path('BackOffice/Widgets/Drafts.php')))->toContain('protected string $resource = DraftResource::class;');
});

it('writes a dashboard', function () {
    ScratchTestCase::command('make:halogen-dashboard', ['name' => 'Sales'])->expectsOutputToContain('Add [App\Admin\Dashboards\SalesDashboard::class]')->assertSuccessful();

    expect(File::get(app_path('Admin/Dashboards/SalesDashboard.php')))->toContain("{\n    public function ability(): string\n    {\n        return 'open-admin';", "return [\n            //\n        ];")->not()->toContain('Slug');
});

it('writes a home that counts the users until the panel has a resource', function () {
    ScratchTestCase::command('make:halogen-dashboard', ['name' => 'Overview', '--home' => true])->expectsOutputToContain('Widget [App\Admin\Widgets\OverviewStats] created')->assertSuccessful();

    expect(File::get(app_path('Admin/Dashboards/OverviewDashboard.php')))->toContain("use App\Admin\Widgets\OverviewStats;\nuse Halogen\Attributes\Slug;\nuse Halogen\Dashboard;\n\n// The panel's home.\n#[Slug('')]\nclass OverviewDashboard extends Dashboard\n", "return [\n            OverviewStats::class,\n        ];")
        ->and(File::get(app_path('Admin/Widgets/OverviewStats.php')))->toContain("Stat::count(__('Users'), \$context->scope(User::query())),")
        ->and('App\Admin\Dashboards\OverviewDashboard')->toHaveMethod('slug');
});

it('counts the records of the panel\'s resources on its home, and keeps a widget that exists', function () {
    listArticles();
    ScratchTestCase::command('make:halogen-dashboard', ['name' => 'Overview', '--home' => true])->assertSuccessful();
    expect(File::get($widget = app_path('Admin/Widgets/OverviewStats.php')))->toContain("Stat::count(__('Articles')")->not()->toContain('User');

    File::put($widget, 'mine');
    ScratchTestCase::command('make:halogen-dashboard', ['name' => 'Overview', '--home' => true, '--force' => true])->doesntExpectOutputToContain('Widget [')->assertSuccessful();
    expect(File::get($widget))->toBe('mine');
});

it('gives a panel one home', function () {
    ScratchTestCase::command('make:halogen-dashboard', ['name' => 'Overview', '--home' => true])->assertSuccessful();
    listArticles(ScratchTestCase::written('App\Admin\Dashboards\OverviewDashboard', Dashboard::class));

    foreach ([[], ['--force' => true]] as $options) {
        ScratchTestCase::command('make:halogen-dashboard', ['name' => 'Start', '--home' => true, ...$options])->expectsOutputToContain('The panel has a home, [App\Admin\Dashboards\OverviewDashboard]')->assertFailed();
    }
    expect(File::exists(app_path('Admin/Dashboards/StartDashboard.php')))->toBeFalse()
        ->and(File::exists(app_path('Admin/Widgets/StartStats.php')))->toBeFalse();
    ScratchTestCase::command('make:halogen-dashboard', ['name' => 'Overview', '--home' => true])->expectsOutputToContain('already exists');
    ScratchTestCase::command('make:halogen-dashboard', ['name' => 'Overview', '--home' => true, '--force' => true])->assertSuccessful();
});

it('writes no home without its widget', function () {
    File::ensureDirectoryExists(app_path('Admin'));
    File::put(app_path('Admin/Widgets'), '');

    expect(fn () => ScratchTestCase::command('make:halogen-dashboard', ['name' => 'Overview', '--home' => true])->run())->toThrow(ErrorException::class)
        ->and(File::exists(app_path('Admin/Dashboards/OverviewDashboard.php')))->toBeFalse();
});

it('writes a widget that shares its name with a class that it uses', function (string $name, array $options) {
    /** @var array<string, mixed> $options */
    listArticles();
    ScratchTestCase::command('make:halogen-widget', ['name' => $name, ...$options])->assertSuccessful();

    expect(File::get(app_path("Admin/Widgets/{$name}.php")))->toContain('\\Halogen\\Widgets\\')->not()->toMatch('/^use .*\\\\'.$name.';/m')
        ->and("App\\Admin\\Widgets\\{$name}")->toHaveMethod('content');
})->with([
    ['StatsOverview', []],
    ['Stat', ['--model' => ['Article']]],
    ['Chart', ['--chart' => true]],
    ['Trend', ['--chart' => true, '--model' => ['Article']]],
    ['WidgetTable', ['--table' => true, '--model' => ['Article']]],
    ['TableWidget', ['--table' => true, '--model' => ['Article']]],
]);
