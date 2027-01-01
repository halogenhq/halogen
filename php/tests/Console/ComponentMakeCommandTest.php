<?php

declare(strict_types=1);

use Halogen\Panel;
use Halogen\Panels;
use Halogen\Renderer;
use Halogen\RendererBundle;
use Halogen\Tests\Console\ScratchTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Str;

uses(ScratchTestCase::class);

final class PartRenderer implements Renderer
{
    public function bundle(): RendererBundle
    {
        $plain = (new PlainRenderer)->bundle();

        return new RendererBundle('part', $plain->directory, $plain->pages, 'part', '@acme/part', $plain->stubs);
    }
}

/** @param list<string> $expected */
it('writes what a resource names and the component that draws it, on the renderer of the panel', function (string $name, string $kind, array $expected) {
    app(Panels::class)->add(Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->definition());
    ScratchTestCase::command('make:halogen-component', ['name' => $name, ...$kind === 'field' ? [] : ["--{$kind}" => true]])
        ->expectsOutputToContain("->components(['{$name}'])")->expectsOutputToContain("{$name}::make(")->assertSuccessful();

    $file = Str::kebab($name);
    expect(File::get(app_path("Admin/Components/{$name}.php")))->toContain("class {$name}\n", "::make(\$column, '{$name}')->props([", ...$expected)
        ->and(File::get(resource_path("js/halogen/components/{$file}.js")))->toBe("// {$kind} {$name} {$name}Props\n")
        ->and(File::get(resource_path('js/halogen-extensions.ts')))->toContain("registerHalogenComponent('{$name}', () => import('./halogen/components/{$file}'));")
        ->and(File::json(resource_path("js/halogen/{$file}.schema.json")))->toHaveKey("\$defs.{$name}Value");
    expect("App\\Admin\\Components\\{$name}")->toHaveMethod('make');
})->with([
    ['MapPicker', 'field', ['use Halogen\Form\CustomField;', '@param Column<Model|Input, mixed> $column', 'make(Column $column): CustomField']],
    ['MapThumb', 'column', ['use Halogen\Table\CustomColumn;', '@param Column<Model, mixed> $column', 'make(Column $column): CustomColumn']],
    ['MapView', 'entry', ['use Halogen\Entries\CustomEntry;', 'make(Column $column): CustomEntry']],
]);

it('gives an application whose module exists the script of the types alone, and says which build it left', function () {
    app(Panels::class)->add(Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->definition());
    File::put(base_path('package.json'), '{"scripts":{"build":"node build.js"}}');
    ScratchTestCase::command('make:halogen-component', ['name' => 'MapPicker'])->expectsOutputToContain('Add [&& npm run build:halogen] to the end of the [build] script')->assertSuccessful();
    File::put(base_path('package.json'), '{"scripts":{"build":"vite build"}}');
    ScratchTestCase::command('make:halogen-component', ['name' => 'MapThumb', '--column' => true])->expectsOutputToContain('npm install --save-dev json-schema-to-typescript')->assertSuccessful();

    expect(File::json(base_path('package.json')))->toMatchArray(['scripts' => ['build' => 'vite build', 'types:halogen' => 'json2ts -i "resources/js/halogen/*.schema.json" -o resources/js/halogen --unreachableDefinitions']]);
});

it('imports a component that is no script with its extension', function () {
    app(Panels::class)->add(Panel::make('admin')->renderer(PartRenderer::class)->accessFor('open-admin')->definition());
    File::ensureDirectoryExists(base_path('stubs/halogen'));
    File::put(base_path('stubs/halogen/component.field.part.stub'), "{{ name }}\n");
    ScratchTestCase::command('make:halogen-component', ['name' => 'MapPicker'])->assertSuccessful();

    expect(File::get(resource_path('js/halogen/components/map-picker.part')))->toBe("MapPicker\n")
        ->and(File::get(resource_path('js/halogen-extensions.ts')))->toContain("import('./halogen/components/map-picker.part')");
});

it('writes a custom element, and registers each in the module once', function () {
    ScratchTestCase::command('make:halogen-component', ['name' => 'Rating', '--element' => true])
        ->expectsOutputToContain("->assetModules([AssetModule::make('/halogen/elements.js')->components(['Rating'])])")
        ->expectsOutputToContain('npx --package json-schema-to-typescript json2ts')->assertSuccessful();
    ScratchTestCase::command('make:halogen-component', ['name' => 'Rating', '--element' => true])->expectsOutputToContain('[public/halogen/components/rating.js] already exists.');
    ScratchTestCase::command('make:halogen-component', ['name' => 'Rating', '--element' => true, '--force' => true])->assertSuccessful();
    ScratchTestCase::command('make:halogen-page', ['name' => 'Calendar', '--custom' => true, '--element' => true])->assertSuccessful();

    expect(File::get(public_path('halogen/components/rating.js')))->toContain("customElements.define('app-rating', Rating);", "import('../../../resources/js/halogen/rating.schema').RatingProps")
        ->and(File::get(public_path('halogen/elements.js')))->toEndWith(<<<'JS'
            import { registerHalogenElement } from '@halogenhq/core/registry';

            registerHalogenElement('Rating', 'app-rating', () => import('./components/rating.js'));
            registerHalogenElement('Calendar', 'app-calendar-page', () => import('./pages/calendar.js'));

            JS)
        ->and(File::exists(base_path('vite.halogen.config.ts')))->toBeFalse();
});

it('lists the component in the module that the panel loads, and prints the line where it finds no such list', function () {
    app(Panels::class)->add(Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->definition());
    $provider = app_path('Providers/AdminPanelProvider.php');
    $panel = fn (string $calls): string => "<?php\n\nnamespace App\\Providers;\n\nuse App\\Models\\User;\nuse Halogen\\Panel;\nuse Halogen\\PanelProvider;\n\nclass AdminPanelProvider extends PanelProvider\n{\n    public function panel(): Panel\n    {\n        return Panel::make('admin')\n            ->accessFor('open-admin'){$calls};\n    }\n}\n";
    File::ensureDirectoryExists(dirname($provider));
    File::put($provider, $panel(''));
    foreach ([['Rating', ['--element' => true]], ['Byline', ['--element' => true, '--entry' => true]], ['LoginHelp', ['--element' => true, '--hook' => true]], ['MapPicker', []]] as [$name, $options]) {
        ScratchTestCase::command('make:halogen-component', ['name' => $name, ...$options])
            ->expectsOutputToContain("[{$name}] listed in the panel's asset module in [app/Providers/AdminPanelProvider.php].")
            ->doesntExpectOutputToContain('Load the module with')->assertSuccessful();
    }
    ScratchTestCase::command('make:halogen-page', ['name' => 'Calendar', '--custom' => true, '--element' => true])->doesntExpectOutputToContain('Load the module with')->assertSuccessful();

    expect(File::get($provider))->toBe(str_replace('use Halogen\Panel;', "use Halogen\AssetModule;\nuse Halogen\Panel;", $panel(<<<'PHP'

                    ->assetModules([AssetModule::make('/halogen/elements.js')->components(['Rating', 'Byline', 'LoginHelp'])->pages(['Calendar']), AssetModule::make('/build/halogen-extensions/extensions.js')->components(['MapPicker'])])
        PHP)));

    File::put($provider, $panel("\n            ->assetModules([\n                AssetModule::make('/halogen/elements.js')->components([\n                    'Rating',\n                ]),\n            ])"));
    ScratchTestCase::command('make:halogen-component', ['name' => 'Stars', '--element' => true])->assertSuccessful();
    ScratchTestCase::command('make:halogen-component', ['name' => 'Stars', '--element' => true, '--force' => true])->doesntExpectOutputToContain('Load the module with')->assertSuccessful();
    expect(File::get($provider))->toContain("                    'Rating',\n                    'Stars',\n                ]),\n            ])");

    File::put($provider, $panel("\n            ->assetModules([\n                AssetModule::make('/halogen/elements.js')->components([\n                    'Rating' // The stars of a review.\n                ])->pages([\n                    // None yet.\n                ]),\n            ])"));
    ScratchTestCase::command('make:halogen-component', ['name' => 'Tides', '--element' => true])->assertSuccessful();
    ScratchTestCase::command('make:halogen-page', ['name' => 'Harbour', '--custom' => true, '--element' => true])->assertSuccessful();
    expect(File::get($provider))->toContain("                    'Rating', // The stars of a review.\n                    'Tides',\n                ])->pages([\n                    // None yet.\n                    'Harbour',\n                ]),\n            ])");

    $grouped = str_replace("use Halogen\Panel;\nuse Halogen\PanelProvider;", 'use Halogen\{AssetModule, Panel, PanelProvider};', $panel(''));
    File::put($provider, $grouped);
    ScratchTestCase::command('make:halogen-component', ['name' => 'Buoys', '--element' => true])->expectsOutputToContain('Load the module with')->assertSuccessful();
    expect(File::get($provider))->toBe($grouped);

    foreach (["\n            ->assetModules([elements('/halogen/elements.js')])" => 'Waves', "\n            ->accessFor('a'); return Panel::make('b')" => 'Peaks'] as $calls => $name) {
        File::put($provider, $panel($calls));
        ScratchTestCase::command('make:halogen-component', ['name' => $name, '--element' => true])->expectsOutputToContain('Load the module with')->assertSuccessful();
        expect(File::get($provider))->toBe($panel($calls));
    }
});

it('writes the component of a render hook, whose props the panel gives', function () {
    ScratchTestCase::command('make:halogen-component', ['name' => 'LoginHelp', '--element' => true, '--hook' => true])
        ->expectsOutputToContain("HookComponent::make(RenderHook::BodyEnd, 'LoginHelp')")->assertSuccessful();
    ScratchTestCase::command('make:halogen-component', ['name' => 'LoginHelp', '--element' => true, '--hook' => true])->expectsOutputToContain('already exists');
    ScratchTestCase::command('make:halogen-component', ['name' => 'Note', '--hook' => true])->expectsOutputToContain('pass --element with --hook');

    expect(File::get(public_path('halogen/components/login-help.js')))->toContain("text.textContent = 'Login Help';", "customElements.define('app-login-help', LoginHelp);")
        ->and(File::get(public_path('halogen/elements.js')))->toContain("registerHalogenElement('LoginHelp', 'app-login-help'")
        ->and(File::json(resource_path('js/halogen/login-help.schema.json')))->toMatchArray(['title' => 'LoginHelpProps', 'type' => 'object'])
        ->and(File::exists(app_path('Admin')))->toBeFalse();
});

it('leaves what exists alone, and needs a panel for its renderer', function () {
    ScratchTestCase::command('make:halogen-component', ['name' => 'Rating', '--column' => true, '--entry' => true])->expectsOutputToContain('pass one of --column, --entry and --hook');
    ScratchTestCase::command('make:halogen-component', ['name' => 'Rating', '--panel' => 'desk'])->expectsOutputToContain('No panel has the ID [desk]');

    expect(File::exists(app_path('Admin')))->toBeFalse()->and(File::exists(resource_path('js/halogen')))->toBeFalse();
});
