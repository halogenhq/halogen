<?php

declare(strict_types=1);

use Halogen\Discovery;
use Halogen\FormPage;
use Halogen\Panel;
use Halogen\Panels;
use Halogen\Tests\Console\ScratchTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Admin\PostResource;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\File;

uses(ScratchTestCase::class);

/** Writes a class of the scratch application, in a directory of the test's own. */
function classAt(string $name, string $declaration): void
{
    $path = app_path("Found/{$name}.php");
    File::ensureDirectoryExists(dirname($path));
    $namespace = rtrim('App\Found\\'.str_replace('/', '\\', (string) preg_replace('/[^\/]+$/', '', $name)), '\\');
    File::put($path, "<?php\n\nnamespace {$namespace};\n\n{$declaration}\n");
}

/** Reads the directory as a request does, which takes the cache. */
function asRequest(): Discovery
{
    $app = Mockery::mock(Application::class);
    $app->allows([
        'runningInConsole' => false, 'basePath' => base_path(), 'path' => app_path(), 'getNamespace' => 'App\\',
        'bootstrapPath' => base_path('bootstrap/cache/halogen-discovered.php'),
    ]);
    assert($app instanceof Application);

    return new Discovery($app, app('files'));
}

it('finds the resources and the pages of a directory by name, and nothing else in it', function () {
    $page = 'extends \Halogen\Page { protected string $data = \Halogen\Action\NoInput::class; public function ability(): string { return "open"; } public function form(\Halogen\Eloquent\Columns $data): \Halogen\Form\Form { return \Halogen\Form\Form::make([]); } }';
    $resource = '{ public function form(\Halogen\Eloquent\Columns $columns): \Halogen\Form\Form { return \Halogen\Form\Form::make([]); } public function table(\Halogen\Eloquent\Columns $columns): \Halogen\Table\Table { return \Halogen\Table\Table::make([]); } }';
    classAt('ZebraResource', "class ZebraResource extends \\Halogen\\Resource {$resource}");
    classAt('BaseResource', "abstract class BaseResource extends \\Halogen\\Resource {$resource}");
    classAt('AppleResource', 'class AppleResource extends BaseResource {}');
    classAt('Pages/StatusPage', "class StatusPage {$page}");
    classAt('Pages/ProfilePage', 'class ProfilePage '.str_replace(['\Halogen\Page {', 'public function ability'], ['\Halogen\FormPage {', 'public function submit(\Halogen\Action\Input $data): ?\Halogen\Notification { return null; } public function ability'], $page));
    classAt('Support/Helper', 'class Helper {}');
    classAt('notes', '// No class.');

    $panel = fn () => Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open')->resources([PostResource::class])
        ->profile(ScratchTestCase::written('App\Found\Pages\ProfilePage', FormPage::class))
        ->discover(app_path('Found'), app_path('Missing'))->definition();

    expect($panel()->resources)->toBe([PostResource::class, 'App\Found\AppleResource', 'App\Found\ZebraResource'])
        ->and($panel()->pages)->toBe(['App\Found\Pages\StatusPage']);
});

it('keeps what it found for the requests until the panel is cached again, and lets a command see what is new', function () {
    $resource = 'extends \Halogen\ResourceWithoutPages { public function represent(\Illuminate\Database\Eloquent\Model $record): object { return $record; } }';
    classAt('FirstResource', "class FirstResource {$resource}");
    app(Panels::class)->add(Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open')->discover(app_path('Found'))->definition());
    app(Discovery::class)->cache([app_path('Found')]);
    classAt('SecondResource', "class SecondResource {$resource}");

    $both = ['App\Found\FirstResource', 'App\Found\SecondResource'];
    expect(asRequest()->in([app_path('Found')]))->toBe(['App\Found\FirstResource'])
        ->and(app(Discovery::class)->in([app_path('Found')]))->toBe($both);
    expect(Artisan::call('halogen:clear'))->toBe(0)
        ->and(asRequest()->in([app_path('Found')]))->toBe($both);
});
