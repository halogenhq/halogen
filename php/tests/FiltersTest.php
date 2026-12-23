<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Http\ListQuery;
use Halogen\Http\ListRecords;
use Halogen\Http\ListTable;
use Halogen\Http\ListTables;
use Halogen\Resource;
use Halogen\Table\Filter;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Halogen\Tests\Contract\Contract;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\Status;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\TestCase;
use Illuminate\Http\Request;

uses(TestCase::class);

/** @return Columns<Post> */
function post(): Columns
{
    return new Columns(Post::class);
}

it('builds the filters of the corpus', function (string $file, string $name, Closure $build) {
    $corpus = (array) json_decode((string) file_get_contents(Contract::root()."/conformance/corpus/v1/{$file}.json"), true, flags: JSON_THROW_ON_ERROR);
    $expected = collect((array) data_get($corpus, 'cases.*.resource.table.filters.*'))->firstWhere('name', $name);
    $filter = $build();
    assert($filter instanceof Filter);

    expect(json_decode(json_encode($filter->toSchema(), JSON_THROW_ON_ERROR), true))->toEqual($expected)->and($filter->problems())->toBe([]);
})->with([
    'a boolean with a default' => ['filters', 'featured', fn () => TernaryFilter::make(post()->featured)->default(true)],
    'a nullable column with its labels' => ['filters', 'published', fn () => TernaryFilter::nullable(post()->published_at)->name('published')->label('Published')->placeholder('Any')->trueLabel('Published')->falseLabel('Drafts')],
    'several options with a default' => ['filters', 'status', fn () => SelectFilter::make(post()->status)->options(['draft' => 'Draft', 'published' => 'Published'])->multiple()->default(Status::Draft)],
    'a relationship' => ['filters', 'author', fn () => SelectFilter::relationship(post()->author->name)->searchable()->preload()->emptyOption()->emptyOptionLabel('Nobody')],
    'one beside the search' => ['filter-forms', 'status', fn () => SelectFilter::make(post()->status)->options(['draft' => 'Draft', 'published' => 'Published'])->alwaysVisible()],
]);

/** @param Closure(Columns<Post>): Table $table */
function tableOf(Closure $table): ListTable
{
    return app(ListTables::class)->of(new /** @extends Halogen\Resource<Post> */ class($table) extends Resource
    {
        protected string $model = Post::class;

        /** @param Closure(Columns<Post>): Table $build */
        public function __construct(private readonly Closure $build) {}

        public function form(Columns $post): Form
        {
            return Form::make([]);
        }

        public function table(Columns $post): Table
        {
            return ($this->build)($post);
        }
    });
}

it('starts from the default filters and the default sort until the address asks for others', function () {
    $table = tableOf(fn (Columns $post) => Table::make([])
        ->filters([TernaryFilter::make($post->featured)->default(false), SelectFilter::enum($post->status)->multiple()->default(Status::Draft, Status::InReview)])
        ->defaultSort($post->published_at, SortDirection::Descending));
    $read = fn (string $query): array => (array) json_decode((string) json_encode(ListQuery::read(Request::create("/?{$query}"), $table)->toSchema()), true);

    expect($read(''))->toMatchArray(['filters' => ['featured' => '0', 'status' => ['draft', 'in_review']], 'sort' => [['descending' => true, 'name' => 'published_at']]])
        ->and($read('filter[]='))->toMatchArray(['filters' => []])
        ->and($read('filter[featured]=1'))->toMatchArray(['filters' => ['featured' => '1']])
        ->and($read('sort=published_at')['sort'])->toBe([['descending' => false, 'name' => 'published_at']]);
});

it('orders equal records by their key, the way that the last level goes', function () {
    $table = tableOf(fn (Columns $post) => Table::make([])->defaultSort($post->published_at, SortDirection::Descending));
    $sorted = ListRecords::sorted(Post::query(), $table, ListQuery::read(Request::create('/'), $table));

    expect($sorted->toSql())->toEndWith('order by "posts"."published_at" collate nocase desc, "posts"."id" desc');
});

it('withholds what the model hides', function () {
    $table = app(ListTables::class)->of(new /** @extends Halogen\Resource<User> */ class extends Resource
    {
        protected string $model = User::class;

        public function form(Columns $user): Form
        {
            return Form::make([]);
        }

        public function table(Columns $user): Table
        {
            return Table::make([TextColumn::make($user->password)->searchable()->sortable()])
                ->filters([TernaryFilter::nullable($user->remember_token)])
                ->defaultSort($user->password);
        }
    });

    expect([$table->searched(), $table->sortOf('password'), $table->filters, $table->defaultSort])->toBe([[], null, [], null]);
});
