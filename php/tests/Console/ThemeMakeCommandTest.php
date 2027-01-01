<?php

declare(strict_types=1);

use Halogen\Panel;
use Halogen\Panels;
use Halogen\Tests\Console\ScratchTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Illuminate\Support\Facades\File;

uses(ScratchTestCase::class);

beforeEach(fn () => app(Panels::class)->add(Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->definition()));

it("writes the panel's own theme from the renderer's stub", function () {
    ScratchTestCase::command('make:halogen-theme')
        ->expectsOutputToContain('npm install --save-dev tailwindcss @tailwindcss/cli @acme/plain')
        ->expectsOutputToContain("->theme('/build/halogen/theme.css')")->assertSuccessful();
    ScratchTestCase::command('make:halogen-theme')->expectsOutputToContain('already exists')->assertFailed();

    expect(File::get(resource_path('css/halogen/theme.css')))->toBe("@import '@acme/plain/app.css';\n/* npm run build:halogen-theme */\n")
        ->and(File::json(base_path('package.json'))['scripts'])->toHaveKeys(['build', 'build:halogen-theme', 'watch:halogen-theme']);
});

it('needs a panel for its renderer', function () {
    ScratchTestCase::command('make:halogen-theme', ['--panel' => 'desk'])->expectsOutputToContain('No panel has the ID [desk]')->assertFailed();

    expect(File::exists(resource_path('css/halogen')))->toBeFalse();
});
