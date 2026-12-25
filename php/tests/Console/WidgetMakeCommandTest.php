<?php

declare(strict_types=1);

use Halogen\Tests\Console\ScratchTestCase;
use Illuminate\Support\Facades\File;

uses(ScratchTestCase::class);

it('writes figures, a chart and a table over a model of the application', function () {
    File::ensureDirectoryExists(app_path('Admin'));
    File::copy(__DIR__.'/../Fixtures/Scratch/ArticleResource.stub', app_path('Admin/ArticleResource.php'));
    ScratchTestCase::command('make:halogen-widget', ['name' => 'NewsroomOverview', '--model' => 'Article'])->expectsOutputToContain('Add [App\Admin\Widgets\NewsroomOverview::class] to the widgets()')->assertSuccessful();
    ScratchTestCase::command('make:halogen-widget', ['name' => 'ArticlesPerDay', '--chart' => true, '--model' => 'Article'])->assertSuccessful();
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
        ->and(File::get(app_path('Admin/Widgets/ArticlesPerDay.php')))->toContain('extends ChartWidget', "return __('Articles Per Day');", '$days = Trend::of($context->scope(Article::query()), (new Columns(Article::class))->created_at)->last(30)->count();', "Chart::line()->trend(__('Articles'), \$days)")
        ->and(File::get(app_path('Admin/Widgets/LatestArticles.php')))->toContain('/** @extends TableWidget<Article> */', 'use App\Admin\ArticleResource;', 'protected string $resource = ArticleResource::class;', 'return $table->limit(5);');
    foreach (['NewsroomOverview', 'ArticlesPerDay', 'LatestArticles'] as $widget) {
        expect("App\\Admin\\Widgets\\{$widget}")->toHaveMethod('content');
    }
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

it('writes a dashboard, and the panel\'s home', function () {
    ScratchTestCase::command('make:halogen-dashboard', ['name' => 'Sales'])->expectsOutputToContain('Add [App\Admin\Dashboards\SalesDashboard::class]')->assertSuccessful();
    ScratchTestCase::command('make:halogen-dashboard', ['name' => 'Admin', '--home' => true])->assertSuccessful();

    expect(File::get(app_path('Admin/Dashboards/SalesDashboard.php')))->toContain("{\n    public function ability(): string\n    {\n        return 'open-admin';")->not()->toContain('slug')
        ->and(File::get(app_path('Admin/Dashboards/AdminDashboard.php')))->toContain("use Halogen\Attributes\Slug;\nuse Halogen\Dashboard;\n\n// The panel's home.\n#[Slug('')]\nclass AdminDashboard extends Dashboard\n{\n    public function ability()")
        ->and('App\Admin\Dashboards\AdminDashboard')->toHaveMethod('slug');
});
