<?php

declare(strict_types=1);

use App\Models\User;
use Halogen\Tests\Console\ScratchTestCase;
use Illuminate\Support\Facades\File;

uses(ScratchTestCase::class);

it('gives a resource its export', function () {
    ScratchTestCase::command('make:halogen-exporter', ['model' => 'Article', '--panel' => 'nowhere'])->expectsOutputToContain('[App\Nowhere\ArticleResource] is no resource');
    ScratchTestCase::command('make:halogen-resource', ['model' => 'Article', '--no-interaction' => true])->assertSuccessful();
    ScratchTestCase::command('make:halogen-exporter', ['model' => 'Article', '--generate' => true, '--xlsx' => true])
        ->expectsOutputToContain('databaseNotifications()')->expectsOutputToContain('Give the policy an export()')->assertSuccessful();

    $written = File::get(app_path('Admin/ArticleResource.php'));
    expect($written)->toContain("use Halogen\Export\ExportColumn;\nuse Halogen\Export\Exporter;\n", 'public function export(Columns $article): Exporter', 'ExportColumn::make($article->reviewed_at),', '])->formats(new Csv, new Xlsx);')
        ->not()->toContain('ExportColumn::make($article->token)', 'ExportColumn::make($article->notes)', 'ExportColumn::make($article->title)');
    ScratchTestCase::command('make:halogen-exporter', ['model' => 'Article'])->expectsOutputToContain('export()] already exists.');
    expect(File::get(app_path('Admin/ArticleResource.php')))->toBe($written);
    ScratchTestCase::command('make:halogen-exporter', ['model' => 'Article', '--force' => true])->assertSuccessful();
    expect(File::get(app_path('Admin/ArticleResource.php')))->toEndWith("    public function export(Columns \$article): Exporter\n    {\n        return Exporter::make();\n    }\n}\n")
        ->and(substr_count(File::get(app_path('Admin/ArticleResource.php')), 'function export('))->toBe(1);
});

it('gives a resource the import of what its form writes', function () {
    ScratchTestCase::panelOf('press', User::class);
    ScratchTestCase::command('make:halogen-importer', ['model' => 'User', '--panel' => 'press'])->expectsOutputToContain('--tag=halogen-migrations')->assertSuccessful();
    ScratchTestCase::command('make:halogen-resource', ['model' => 'Article', '--panel' => 'press', '--no-interaction' => true])->assertSuccessful();
    ScratchTestCase::command('make:halogen-importer', ['model' => 'Article', '--panel' => 'press'])->assertSuccessful();

    expect(File::get(app_path('Press/UserResource.php')))->toContain('ImportColumn::make($user->email)->requiredMapping(),')->not()->toContain('ImportColumn::make($user->password)')
        ->and(File::get(app_path('Press/ArticleResource.php')))->toContain('ImportColumn::relationship($article->author->name)->requiredMapping(),', 'ImportColumn::make($article->subtitle),');
});
