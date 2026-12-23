<?php

declare(strict_types=1);

use Halogen\Tests\Console\ScratchTestCase;
use Illuminate\Support\Facades\File;

uses(ScratchTestCase::class);

it('writes the manager of a one-to-many relation, without the column that the relation fills in', function () {
    ScratchTestCase::command('make:halogen-relation-manager', ['model' => 'User', 'relation' => 'articles'])
        ->expectsOutputToContain('Add [App\Admin\RelationManagers\UserArticles::class]')->assertSuccessful();

    expect(ScratchTestCase::source('Admin/RelationManagers/UserArticles.php'))
        ->not()->toContain('$article->author', '{{', 'headerActions')
        ->toContain('/** @extends RelationManager<User, Article> */', 'class UserArticles extends RelationManager', "        return \$user->articles;\n", 'TextInput::make($article->title)->required()');
});

it('writes the manager of a many-to-many relation, which attaches and detaches', function () {
    ScratchTestCase::command('make:halogen-relation-manager', ['model' => 'User', 'relation' => 'bookmarks', '--panel' => 'back-office'])->assertSuccessful();

    expect(File::get(app_path('BackOffice/RelationManagers/UserBookmarks.php')))
        ->toContain('namespace App\BackOffice\RelationManagers;', '->recordActions([EditAction::make(), DetachAction::make()])->toolbarActions([DetachBulkAction::make()]);', 'return [CreateAction::make(), AttachAction::make()];', 'Select::relationship($article->author->name)');
});

it('refuses what is no relation to list', function () {
    ScratchTestCase::command('make:halogen-relation-manager', ['model' => 'Article', 'relation' => 'author'])
        ->expectsOutputToContain("[App\Models\Article::author()] doesn't return a HasMany");
    ScratchTestCase::command('make:halogen-relation-manager', ['model' => 'Article', 'relation' => 'delete'])->expectsOutputToContain('[App\Models\Article::delete()]');
    expect(File::exists(app_path('Admin')))->toBeFalse();
});
