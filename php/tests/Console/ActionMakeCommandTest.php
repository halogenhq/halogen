<?php

declare(strict_types=1);

use Halogen\Tests\Console\ScratchTestCase;
use Illuminate\Support\Facades\File;

uses(ScratchTestCase::class);

it('writes an action of a record', function () {
    ScratchTestCase::command('make:halogen-action', ['name' => 'Publish', '--model' => 'Article'])
        ->expectsOutputToContain("Add [App\Admin\Actions\Publish::class] to the recordActions() of the resource's table.")->assertSuccessful();

    expect(File::get(app_path('Admin/Actions/Publish.php')))->toBe(<<<'PHP'
        <?php

        namespace App\Admin\Actions;

        use App\Models\Article;
        use Halogen\Action\Action;
        use Halogen\Action\ActionResult;
        use Halogen\Action\Definition;
        use Halogen\Action\Input;
        use Illuminate\Database\Eloquent\Model;

        /** @extends Action<Article> */
        class Publish extends Action
        {
            protected string $model = Article::class;

            public function ability(): string
            {
                return 'update';
            }

            public function definition(Definition $action): Definition
            {
                return $action->requiresConfirmation();
            }

            public function handle(Model $record, Input $input): ActionResult
            {
                return ActionResult::success('Done.');
            }
        }

        PHP)->and(File::exists(app_path('Admin/Actions/PublishInput.php')))->toBeFalse();
});

it('writes an action of the selection, with what its modal asks for', function () {
    ScratchTestCase::command('make:halogen-action', ['name' => 'Archive', '--model' => 'Article', '--bulk' => true, '--input' => true, '--panel' => 'back-office'])
        ->expectsOutputToContain('to the toolbarActions()')->assertSuccessful();

    expect(File::get(app_path('BackOffice/Actions/Archive.php')))
        ->toContain('/** @extends BulkAction<Article, ArchiveInput> */', 'return $action->schema(ArchiveInput::class, fn (Columns $input): array => [', "            Textarea::make(\$input->note),\n        ]);", 'Input $input): void')
        ->and(File::get(app_path('BackOffice/Actions/ArchiveInput.php')))->toContain('namespace App\BackOffice\Actions;', 'final readonly class ArchiveInput implements Input', 'public ?string $note,');
});

it("writes an action of a page's header", function () {
    ScratchTestCase::command('make:halogen-action', ['name' => 'PurgeCache', '--page' => true])->expectsOutputToContain('Add [App\Admin\Actions\PurgeCache::class] to the headerActions() of a page.')->assertSuccessful();
    ScratchTestCase::command('make:halogen-action', ['name' => 'Invite', '--page' => true, '--input' => true])->assertSuccessful();
    ScratchTestCase::command('make:halogen-action', ['name' => 'Invite', '--page' => true, '--bulk' => true])->expectsOutputToContain('runs on no record');

    expect(File::get(app_path('Admin/Actions/PurgeCache.php')))->toBe(<<<'PHP'
        <?php

        namespace App\Admin\Actions;

        use Halogen\Action\ActionResult;
        use Halogen\Action\Definition;
        use Halogen\Action\Input;
        use Halogen\Action\PageAction;

        class PurgeCache extends PageAction
        {
            public function ability(): string
            {
                return 'open-admin';
            }

            public function definition(Definition $action): Definition
            {
                return $action->requiresConfirmation();
            }

            public function handle(Input $input): ActionResult
            {
                return ActionResult::success('Done.');
            }
        }

        PHP)->and(File::get(app_path('Admin/Actions/Invite.php')))->toContain("use Halogen\Form\Textarea;\n\n/** @extends PageAction<InviteInput> */\nclass Invite", 'return $action->schema(InviteInput::class');
});

it('writes a test beside the action', function () {
    ScratchTestCase::command('make:halogen-action', ['name' => 'Publish', '--model' => 'Article', '--test' => true])->assertSuccessful();
    ScratchTestCase::command('make:halogen-action', ['name' => 'Archive', '--model' => 'Article', '--bulk' => true, '--test' => true])->assertSuccessful();

    expect(File::get(base_path('tests/Feature/Admin/Actions/PublishTest.php')))->toBe(<<<'PHP'
        <?php

        namespace Tests\Feature\Admin\Actions;

        use App\Admin\Actions\Publish;
        use App\Admin\ArticleResource;
        use App\Models\Article;
        use App\Models\User;
        use Halogen\Testing\InteractsWithPanels;
        use Illuminate\Foundation\Testing\RefreshDatabase;
        use Tests\TestCase;

        class PublishTest extends TestCase
        {
            use InteractsWithPanels, RefreshDatabase;

            public function test_it_runs_on_a_record(): void
            {
                $article = Article::factory()->create();

                $this->actingAs(User::factory()->create())
                    ->panel('admin')
                    ->resource(ArticleResource::class)
                    ->callAction(Publish::class, $article)
                    ->assertSaved();
            }
        }

        PHP)
        ->and(File::get(base_path('tests/Feature/Admin/Actions/ArchiveTest.php')))->toContain('$articles = Article::factory()->count(2)->create();', '->callBulkAction(Archive::class, $articles->all())');
});

it('leaves what exists alone, unless forced', function () {
    File::ensureDirectoryExists(app_path('Admin/Actions'));
    File::put(app_path('Admin/Actions/PublishInput.php'), 'mine');
    $command = ['name' => 'Publish', '--model' => 'Article', '--input' => true];

    ScratchTestCase::command('make:halogen-action', $command)->expectsOutputToContain('[App\Admin\Actions\PublishInput] already exists.');
    expect(File::get(app_path('Admin/Actions/PublishInput.php')))->toBe('mine')->and(File::exists(app_path('Admin/Actions/Publish.php')))->toBeFalse();
    ScratchTestCase::command('make:halogen-action', [...$command, '--force' => true])->assertSuccessful();
    expect(File::get(app_path('Admin/Actions/PublishInput.php')))->not->toBe('mine');
});

it('asks for the model', function () {
    ScratchTestCase::command('make:halogen-action', ['name' => 'Publish'])->expectsQuestion('Which model does the action run on?', 'Role')
        ->expectsOutputToContain('[App\Models\Role] is no Eloquent model.');
    ScratchTestCase::command('make:halogen-action', ['name' => 'Publish', '--no-interaction' => true])->expectsOutputToContain('Name the model that the action runs on with --model.');
    expect(File::exists(app_path('Admin')))->toBeFalse();
});
