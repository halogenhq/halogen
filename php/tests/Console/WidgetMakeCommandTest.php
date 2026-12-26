<?php

declare(strict_types=1);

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

it('writes figures, a chart and a table over a model of the application', function () {
    File::ensureDirectoryExists(app_path('Admin'));
    File::copy(__DIR__.'/../Fixtures/Scratch/ArticleResource.stub', app_path('Admin/ArticleResource.php'));
    ScratchTestCase::command('make:halogen-widget', ['name' => 'NewsroomOverview', '--model' => ['Article']])->expectsOutputToContain('Add [App\Admin\Widgets\NewsroomOverview::make()->columnSpan(1)] to the widgets()')->assertSuccessful();
    ScratchTestCase::command('make:halogen-widget', ['name' => 'ArticlesPerDay', '--chart' => true, '--model' => ['Article']])->assertSuccessful();
    ScratchTestCase::command('make:halogen-widget', ['name' => 'LatestArticles', '--table' => true, '--resource' => 'ArticleResource'])->assertSuccessful();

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
        ->and(File::get(app_path('Admin/Widgets/ArticlesPerDay.php')))->toContain('extends ChartWidget', "return __('Articles per day');", '$days = Trend::of($context->scope(Article::query()), (new Columns(Article::class))->created_at)->last(30)->count();', "Chart::line()->trend(__('Articles'), \$days)")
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

it('refuses two kinds, and a table of no resource', function () {
    ScratchTestCase::command('make:halogen-widget', ['name' => 'Both', '--chart' => true, '--table' => true])->expectsOutputToContain('pass one of --chart and --table');
    ScratchTestCase::command('make:halogen-widget', ['name' => 'Latest', '--table' => true])->expectsOutputToContain('name it with --resource');
    ScratchTestCase::command('make:halogen-widget', ['name' => 'Latest', '--table' => true, '--resource' => 'Nothing'])->expectsOutputToContain('[App\Admin\Nothing] is no resource');

    expect(File::exists(app_path('Admin/Widgets')))->toBeFalse();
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
    File::ensureDirectoryExists(app_path('Admin'));
    File::copy(__DIR__.'/../Fixtures/Scratch/ArticleResource.stub', app_path('Admin/ArticleResource.php'));
    app(Panels::class)->add(Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open')->resources([ScratchTestCase::written('App\Admin\ArticleResource', Resource::class)])->definition());
    ScratchTestCase::command('make:halogen-dashboard', ['name' => 'Overview', '--home' => true])->assertSuccessful();
    expect(File::get($widget = app_path('Admin/Widgets/OverviewStats.php')))->toContain("Stat::count(__('Articles')")->not()->toContain('User');

    File::put($widget, 'mine');
    ScratchTestCase::command('make:halogen-dashboard', ['name' => 'Overview', '--home' => true, '--force' => true])->doesntExpectOutputToContain('Widget [')->assertSuccessful();
    expect(File::get($widget))->toBe('mine');
});
