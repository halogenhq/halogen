<?php

declare(strict_types=1);

use App\Models\Article;
use App\Models\User;
use Halogen\Tests\Console\ScratchTestCase;
use Illuminate\Support\Facades\File;

uses(ScratchTestCase::class);

it('writes the manager of a one-to-many relation, without the column that the relation fills in', function () {
    ScratchTestCase::panelOf('admin', Article::class);
    ScratchTestCase::command('make:halogen-relation-manager', ['model' => 'User', 'relation' => 'articles'])
        ->expectsOutputToContain('Add [App\Admin\RelationManagers\UserArticles::class] to the relationManagers() of UserResource')->assertSuccessful();

    expect(ScratchTestCase::source('Admin/RelationManagers/UserArticles.php'))
        ->not()->toContain('$article->author', '{{', 'headerActions')
        ->toContain('/** @extends RelationManager<User, Article> */', 'class UserArticles extends RelationManager', "        return \$user->articles;\n", 'TextInput::make($article->title)->required()');
});

it('writes the manager of a many-to-many relation, which attaches and detaches', function () {
    ScratchTestCase::panelOf('back-office', User::class, Article::class);
    ScratchTestCase::command('make:halogen-relation-manager', ['model' => 'User', 'relation' => 'bookmarks', '--panel' => 'back-office'])->assertSuccessful();

    expect(File::get(app_path('BackOffice/RelationManagers/UserBookmarks.php')))
        ->toContain('namespace App\BackOffice\RelationManagers;', '->recordActions([EditAction::make(), DetachAction::make()])->toolbarActions([DetachBulkAction::make()]);', 'return [CreateAction::make(), AttachAction::make()];', 'Select::relationship($article->author->name)');
});

it('refuses a relation whose model has no resource, and names what gives it one', function () {
    ScratchTestCase::command('make:halogen-relation-manager', ['model' => 'User', 'relation' => 'articles'])
        ->expectsOutputToContain('Run [php artisan make:halogen-resource Article] first.')->assertSuccessful();
    ScratchTestCase::command('make:halogen-resource', ['model' => 'Article', '--panel' => 'back-office', '--no-interaction' => true])->assertSuccessful();
    ScratchTestCase::command('make:halogen-relation-manager', ['model' => 'User', 'relation' => 'articles', '--panel' => 'back-office'])
        ->expectsOutputToContain("Add [App\BackOffice\ArticleResource::class] to the panel's resources() first.");

    expect(File::exists(app_path('Admin')))->toBeFalse()->and(File::exists(app_path('BackOffice/RelationManagers')))->toBeFalse();
});

it('adds the manager to the resource of its owner, whose list of them it reads', function (string $kept, string $listed) {
    ScratchTestCase::panelOf('admin', User::class, Article::class);
    $path = app_path('Admin/UserResource.php');
    File::put($path, rtrim(rtrim(File::get($path)), '}')."\n    public function relationManagers(): array\n    {\n        {$kept}\n    }\n}\n");
    ScratchTestCase::command('make:halogen-relation-manager', ['model' => 'User', 'relation' => 'articles'])->assertSuccessful();

    expect(File::get($path))->toContain("    {\n        {$listed}\n    }\n}\n");
})->with([
    ['return [];', 'return [UserArticles::class];'],
    ['return [Kept::class];', 'return [Kept::class, UserArticles::class];'],
    ["return [\n            Kept::class,\n        ];", "return [\n            Kept::class,\n            UserArticles::class,\n        ];"],
    ['return [UserArticles::class];', 'return [UserArticles::class];'],
    ["return [RelationGroup::make('Writing', [])];", "return [RelationGroup::make('Writing', [])];"],
]);

it('refuses what is no relation to list', function () {
    ScratchTestCase::command('make:halogen-relation-manager', ['model' => 'Article', 'relation' => 'author'])
        ->expectsOutputToContain("[App\Models\Article::author()] doesn't return a HasMany");
    ScratchTestCase::command('make:halogen-relation-manager', ['model' => 'Article', 'relation' => 'delete'])->expectsOutputToContain('[App\Models\Article::delete()]');
    expect(File::exists(app_path('Admin')))->toBeFalse();
});
