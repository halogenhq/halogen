<?php

declare(strict_types=1);

use Halogen\Declarations;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\InvalidDeclarations;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Tests\Fixtures\Admin;
use Halogen\Tests\Fixtures\Faults;
use Halogen\Tests\Fixtures\Models\Comment;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\TestCase;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;

uses(TestCase::class);

/**
 * @param  Closure(Declarations): void  $check
 * @return list<string>
 */
function problems(Closure $check): array
{
    try {
        $check(app(Declarations::class));
    } catch (InvalidDeclarations $invalid) {
        return array_map(
            fn (string $problem) => str_replace(['Halogen\Tests\Fixtures\Models\\', 'Halogen\Tests\Fixtures\Policies\\', Faults\PostResource::class.'::'], '', $problem),
            $invalid->problems,
        );
    }

    return [];
}

it('passes a resource whose columns the models and the tables hold', function () {
    expect(problems(fn (Declarations $declarations) => $declarations->checkWithSchema([new Admin\PostResource, new Admin\UserResource])))->toBe([]);
});

it('lists every problem that the models show in PHP, with no query', function () {
    DB::enableQueryLog();

    expect(problems(fn (Declarations $declarations) => $declarations->check([new Faults\PostResource])))->toBe([
        'form(): TextInput [settings] takes text or a number, and the column holds JSON.',
        'form(): Select [comments.body] needs a BelongsTo relation, and comments() is a HasMany.',
        'form(): Select [author.nmae]: the panel has no resource of User, whose query and policy say which records it offers.',
        'table(): TextColumn [writer.name]: Post declares no relation writer(). A relation is a method with its return type, such as BelongsTo.',
        'table(): TextColumn [fee] asks for the ability [viewFees], which PostPolicy lacks.',
        'table(): IconColumn [published_at] takes a boolean, and the column holds a date.',
        "table(): TextColumn [comments.body] can't be sortable(), since comments() is a HasMany.",
        'table(): SelectFilter [title] needs a column that the model casts to a backed enum.',
        'table(): SelectFilter [title] has no options.',
        'table(): SelectFilter [comments.body] needs a BelongsTo relation, and comments() is a HasMany.',
        'table(): SelectFilter [author.password]: the panel has no resource of User, whose query and policy say which records it offers.',
        'table(): SelectFilter [author.password] would tell what User hides.',
        "table(): SelectFilter [author.password] can't have an emptyOption() with multiple().",
        'table(): SelectFilter [status] offers no live for its default().',
        'table(): two filters are [title]. Give one a name() of its own.',
        'table(): two filters are [heading]. Give one a name() of its own.',
    ])->and(DB::getQueryLog())->toBe([]);
});

it('lists the columns that the tables lack too', function () {
    expect(problems(fn (Declarations $declarations) => $declarations->checkWithSchema([new Faults\PostResource])))->toBe([
        'form(): TextInput [titel]: the table [posts] has no column [titel].',
        'form(): TextInput [settings] takes text or a number, and the column holds JSON.',
        'form(): Toggle [title] takes a boolean, and the column holds text.',
        'form(): Select [comments.body] needs a BelongsTo relation, and comments() is a HasMany.',
        'form(): Select [author.nmae]: the panel has no resource of User, whose query and policy say which records it offers.',
        'form(): Select [author.nmae]: the table [users] has no column [nmae].',
        'form(): TextInput [exists]: the table [posts] has no column [exists].',
        'form(): TextInput [sub_title]: the table [posts] has no column [sub_title].',
        'table(): TextColumn [comments_count]: the table [posts] has no column [comments_count].',
        'table(): TextColumn [writer.name]: Post declares no relation writer(). A relation is a method with its return type, such as BelongsTo.',
        'table(): TextColumn [fee] asks for the ability [viewFees], which PostPolicy lacks.',
        'table(): IconColumn [published_at] takes a boolean, and the column holds a date.',
        "table(): TextColumn [comments.body] can't be sortable(), since comments() is a HasMany.",
        'table(): TernaryFilter [title] takes a boolean, and the column holds text.',
        'table(): SelectFilter [title] needs a column that the model casts to a backed enum.',
        'table(): SelectFilter [title] has no options.',
        'table(): SelectFilter [comments.body] needs a BelongsTo relation, and comments() is a HasMany.',
        'table(): SelectFilter [author.password]: the panel has no resource of User, whose query and policy say which records it offers.',
        'table(): SelectFilter [author.password] would tell what User hides.',
        "table(): SelectFilter [author.password] can't have an emptyOption() with multiple().",
        'table(): SelectFilter [status] offers no live for its default().',
        'table(): two filters are [title]. Give one a name() of its own.',
        'table(): two filters are [heading]. Give one a name() of its own.',
        'table(): defaultSort() [rank]: the table [posts] has no column [rank].',
    ]);
});

it('reports a relation given for a column, and a column of another model', function () {
    $relation = new /** @extends Halogen\Resource<Post> */ class extends Resource
    {
        protected string $model = Post::class;

        public function form(Columns $post): Form
        {
            return Form::make([TextInput::make($post->author)]); // @phpstan-ignore argument.type
        }

        public function table(Columns $post): Table
        {
            return Table::make([]);
        }
    };
    $other = new /** @extends Halogen\Resource<Post> */ class extends Resource
    {
        protected string $model = Post::class;

        public function form(Columns $post): Form
        {
            return Form::make([TextInput::make((new Columns(User::class))->name)]);
        }

        public function table(Columns $post): Table
        {
            return Table::make([]);
        }
    };

    $problems = problems(fn (Declarations $declarations) => $declarations->check([$relation, $other]));

    expect($problems)->toHaveCount(2)
        ->and($problems[0])->toContain('must be of type Halogen\Eloquent\Column, Halogen\Eloquent\Relation given')
        ->and($problems[1])->toEndWith("TextInput [name] names a column of User, but the resource's model is Post.");
});

it('reports a model without a policy, and a policy that leaves out what the pages ask for', function () {
    $comments = new /** @extends Halogen\Resource<Comment> */ class extends Resource
    {
        protected string $model = Comment::class;

        public function form(Columns $comment): Form
        {
            return Form::make([]);
        }

        public function table(Columns $comment): Table
        {
            return Table::make([]);
        }
    };
    $check = fn (): array => problems(fn (Declarations $declarations) => $declarations->check([$comments]));
    expect($check())->toHaveCount(1)->and($check()[0])->toEndWith('Comment has no policy, so the panel lets nobody reach it.');

    Gate::policy(Comment::class, (new class
    {
        public function viewAny(User $user): bool
        {
            return true;
        }
    })::class);
    expect($check())->toHaveCount(1)->and($check()[0])->toEndWith('lacks create(), update(), delete().');
});
