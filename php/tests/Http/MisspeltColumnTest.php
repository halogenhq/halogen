<?php

declare(strict_types=1);

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\InvalidDeclarations;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Admin\PostResource;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Policies\PostPolicy;
use Halogen\Tests\PanelTestCase;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Casts\Attribute;
use Illuminate\Support\Facades\DB;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\withoutExceptionHandling;

uses(PanelTestCase::class);

beforeEach(function () {
    config(['app.debug' => true]);
    app()->detectEnvironment(fn (): string => 'local');
    withoutExceptionHandling();
    actingAs(User::query()->create(['name' => 'Ada', 'email' => 'ada@example.com', 'password' => 'secret-password', 'role' => 'admin']));
});

#[UsePolicy(PostPolicy::class)]
final class TitledPost extends Post
{
    protected $table = 'posts';

    /** @return Attribute<string, never> */
    protected function titles(): Attribute
    {
        return Attribute::get(fn (): string => 'Several');
    }
}

/** @extends Halogen\Resource<Post> */
abstract class ServedPosts extends Resource
{
    protected string $model = Post::class;

    protected string $column = 'title';

    protected string $field = 'title';

    protected ?string $searched = null;

    public function slug(): string
    {
        return 'posts';
    }

    public function form(Columns $post): Form
    {
        return Form::make([TextInput::make($this->named($this->field))->required()]);
    }

    public function table(Columns $post): Table
    {
        $table = Table::make([TextColumn::make($this->named($this->column))]);

        return $this->searched === null ? $table : $table->searchable([$this->named($this->searched)]);
    }

    /** @return ModelColumn<Post, string> */
    private function named(string $name): ModelColumn
    {
        return new ModelColumn($this->model, $name);
    }
}

it('fails on the page of a resource whose list or form misspells a column', function (Resource $served, string $problem) {
    app()->instance(PostResource::class, $served);

    expect(fn () => get('/admin/posts'))->toThrow(InvalidDeclarations::class, $problem);
    get('/admin/users')->assertOk();
})->with([
    'the list' => [fn () => new class extends ServedPosts
    {
        protected string $column = 'titel';
    }, 'TextColumn [titel]: the table [posts] has no column [titel]. Did you mean [title]?'],
    'the form' => [fn () => new class extends ServedPosts
    {
        protected string $field = 'featurd';
    }, 'TextInput [featurd]: the table [posts] has no column [featurd]. Did you mean [featured]?'],
    'a search in a JSON column' => [fn () => new class extends ServedPosts
    {
        protected ?string $searched = 'setting->en';
    }, 'searchable() [setting->en]: the table [posts] has no column [setting]. Did you mean [settings]?'],
]);

it('serves a page whose names something else than the table may give', function (Resource $served) {
    app()->instance(PostResource::class, $served);

    get('/admin/posts')->assertOk();
})->with([
    'a name like no column' => [fn () => new class extends ServedPosts
    {
        protected string $column = 'byline';
    }],
    'a search at a path of a JSON column' => [fn () => new class extends ServedPosts
    {
        protected ?string $searched = 'settings->en';
    }],
    'an accessor' => [fn () => new class extends ServedPosts
    {
        protected string $model = TitledPost::class;

        protected string $column = 'titles';
    }],
    'a query that selects its own' => [fn () => new class extends ServedPosts
    {
        protected string $column = 'titles';

        public function query(Builder $query): Builder
        {
            return $query->select('posts.*')->selectRaw("'x' as titles");
        }
    }],
    'a hook that takes the value away' => [fn () => new class extends ServedPosts
    {
        protected string $field = 'titles';

        public function mutateBeforeCreate(array $attributes): array
        {
            return array_diff_key($attributes, ['titles' => true]);
        }
    }],
]);

it('reads the tables of the served resource alone, and none without debug or in a test', function () {
    $read = function (): array {
        DB::flushQueryLog();
        DB::enableQueryLog();
        get('/admin/posts')->assertOk();

        return array_values(array_filter(array_column(DB::getQueryLog(), 'query'), fn (string $query): bool => preg_match('/table_xinfo|information_schema|pg_attribute/', $query) === 1));
    };
    // The list caches what it reads of its own.
    $read();
    $columns = count($read());
    config(['app.debug' => false]);
    $without = count($read());
    config(['app.debug' => true]);
    app()->detectEnvironment(fn (): string => 'testing');

    // The posts' and their authors'.
    expect([$columns, $without, count($read())])->toBe([2, 0, 0]);
});
