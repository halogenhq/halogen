<?php

declare(strict_types=1);

use Halogen\Action\Definition;
use Halogen\Action\ResourceAction;
use Halogen\Eloquent\Columns;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\MarkdownEditor;
use Halogen\Form\Select;
use Halogen\Schema\Operation;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\ArticleResource;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\IssueResource;
use Halogen\Tests\Fixtures\Newsroom\MoveInput;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\Series;
use Halogen\Tests\Fixtures\Newsroom\Tag;
use Halogen\Tests\NewsroomTestCase;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(NewsroomTestCase::class);

/** @extends ResourceAction<Article, MoveInput> */
class PlanArticles extends ResourceAction
{
    public function ability(): string
    {
        return 'create';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(MoveInput::class, fn (Columns $input, Columns $article): array => [
            Select::relationship($article->issue->title)->createOptionForm()->editOptionForm(),
        ]);
    }

    public function handle(MoveInput $input): null
    {
        return null;
    }
}

/** @return array{Publication, Issue, Article} */
function articleIn(string $role): array
{
    $publication = publication('forge');
    $editor = editor($publication);
    $editor->forceFill(['role' => $role])->save();
    actingAs($editor);
    $issue = Issue::query()->create(['publication_id' => $publication->id, 'title' => 'Spring']);

    return [$publication, $issue, Article::query()->create(['issue_id' => $issue->id, 'author_id' => $editor->id, 'title' => 'Lead'])];
}

beforeEach(fn () => app()->bind(ArticleResource::class, fn () => new class extends ArticleResource
{
    public function indexHeaderActions(): array
    {
        return [PlanArticles::class];
    }
}));

it('opens an option form from the modal of an action', function (string $form) {
    [, $issue, $article] = articleIn('editor');
    $url = str_replace(['{article}', '{issue}'], [(string) $article->id, (string) $issue->id], "/newsroom/forge/{$form}/fields/issue_id/option-form");

    getJson($url)->assertOk()->assertJsonPath('heading', 'Create issue');
    postJson($url, ['title' => ''])->assertOnlyJsonValidationErrors(['title']);
    postJson($url, ['title' => 'x'], ['Precognition' => 'true'])->assertNoContent();
    postJson($url, ['title' => 'Autumn'])->assertStatus(302);
    $created = Issue::query()->where('title', 'Autumn')->sole();
    expect(Session::get('inertia.flash_data.option'))->toBe(['label' => 'Autumn', 'value' => (string) $created->id]);

    getJson("{$url}/{$created->id}")->assertOk()->assertJsonPath('heading', 'Edit issue');
    patchJson("{$url}/{$created->id}", ['title' => 'Winter'])->assertStatus(302);
    expect($created->refresh()->title)->toBe('Winter');
    getJson("{$url}/999")->assertNotFound();
})->with([
    'of a record' => 'articles/{article}/actions/move',
    'of a resource' => 'articles/actions/plan-articles',
    'of a selection' => 'articles/bulk-actions/move-selected',
    "of a relation's record" => 'issues/{issue}/relations/articles/{article}/actions/move',
    "of a relation's selection" => 'issues/{issue}/relations/articles/bulk-actions/move-selected',
]);

it('opens no option form from the modal of an action that the user may not run', function () {
    [, $issue, $article] = articleIn('proofreader');
    foreach (["{$article->id}/actions/move", 'actions/plan-articles', 'bulk-actions/move-selected'] as $form) {
        $url = "/newsroom/forge/articles/{$form}/fields/issue_id/option-form";
        getJson($url)->assertForbidden();
        postJson($url, ['title' => 'Autumn'])->assertForbidden();
        patchJson("{$url}/{$issue->id}", ['title' => 'Autumn'])->assertForbidden();
    }
    expect(Issue::query()->pluck('title')->all())->toBe(['Spring']);
});

it('opens no option form from what an action does not have', function () {
    [, , $article] = articleIn('editor');
    foreach (["{$article->id}/actions/move/fields/number", 'bulk-actions/move-selected/fields/nothing'] as $field) {
        getJson("/newsroom/forge/articles/{$field}/option-form")->assertForbidden();
    }
    foreach (["{$article->id}/actions/nothing", '999/actions/move', 'actions/move', 'bulk-actions/move'] as $form) {
        getJson("/newsroom/forge/articles/{$form}/fields/issue_id/option-form")->assertNotFound();
    }
});

it("grants the option forms of an action's modal", function () {
    articleIn('editor');
    $page = wire(propsOf(get('/newsroom/forge/articles'), 'ResourcesIndexProps'));
    foreach (['resource.table.recordActions' => 'move', 'resource.table.toolbarActions' => 'move-selected', 'headerActions' => 'plan-articles'] as $place => $name) {
        $schema = Arr::first((array) data_get($page, $place), fn (mixed $item): bool => data_get($item, 'name') === $name);
        expect(shownFields(data_get($schema, 'schema'))['issue_id'])->toMatchArray(['createOptionForm' => true, 'editOptionForm' => true]);
    }
});

it("opens an option form from a relation manager's form", function () {
    [$publication, $issue] = articleIn('editor');
    $url = "/newsroom/forge/issues/{$issue->id}/relations/series/fields/tags/option-form";

    getJson($url)->assertOk()->assertJsonPath('heading', 'Create tag');
    postJson($url, ['name' => 'Rust'])->assertStatus(302);
    $tag = Tag::query()->sole();
    expect($tag->publication_id)->toBe($publication->id)->and(Session::get('inertia.flash_data.option'))->toBe(['label' => 'Rust', 'value' => (string) $tag->id]);
    expect(Series::query()->count())->toBe(0);

    actingAs(tap(Editor::query()->sole(), fn (Editor $editor) => $editor->forceFill(['role' => 'proofreader'])->save()));
    getJson($url)->assertForbidden();
    postJson($url, ['name' => 'PHP'])->assertForbidden();
    expect(Tag::query()->count())->toBe(1);
});

it('renders the entry of a column with Markdown, beside the stored text of a field that shows', function () {
    app()->bind(IssueResource::class, fn () => new class extends IssueResource
    {
        public function form(Columns $issue): Form
        {
            return Form::make([
                MarkdownEditor::make($issue->title)->required(),
                TextEntry::make($issue->title)->markdown(),
                MarkdownEditor::make($issue->note)->nullable()->hiddenOn(Operation::Edit),
                TextEntry::make($issue->note)->markdown(),
            ]);
        }
    });
    [, $issue, $article] = articleIn('editor');
    $issue->update(['title' => 'Spring *fair*', 'note' => 'Print *twice*']);

    $edited = get("/newsroom/forge/issues/{$issue->id}/edit")->assertOk()->inertiaProps('record');
    $option = getJson("/newsroom/forge/articles/{$article->id}/actions/move/fields/issue_id/option-form/{$issue->id}")->assertOk()->json('record');
    $viewed = getJson("/newsroom/forge/issues/{$issue->id}/record-view")->assertOk()->json('record');

    expect($edited)->toMatchArray(['title' => 'Spring *fair*', 'note' => 'Print <em>twice</em>', '$html' => ['title' => 'Spring <em>fair</em>']])
        ->and($option)->toMatchArray(['title' => 'Spring *fair*', 'note' => 'Print <em>twice</em>', '$html' => ['title' => 'Spring <em>fair</em>']])
        ->and($viewed)->toMatchArray(['title' => 'Spring <em>fair</em>', 'note' => 'Print <em>twice</em>'])
        ->and($viewed)->not->toHaveKey('$html');
});
