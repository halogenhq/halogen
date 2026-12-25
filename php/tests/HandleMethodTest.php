<?php

declare(strict_types=1);

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Action\BulkAction;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\HandleMethod;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Action\ResourceAction;
use Halogen\Declarations;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\InvalidDeclarations;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Tests\Fixtures\Desk\PublishInput;
use Halogen\Tests\Fixtures\Desk\SignInput;
use Halogen\Tests\Fixtures\Faults\Hold;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\TestCase;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

uses(TestCase::class);

/**
 * What the boot says of an action that a resource of posts places.
 *
 * @param  Action<Post, PublishInput>|BulkAction<Post, PublishInput>|BulkCollectionAction<Post, PublishInput>|ResourceAction<Post, PublishInput>  $action
 * @param  class-string<Input>|null  $input
 */
function handleProblem(Action|BulkAction|BulkCollectionAction|ResourceAction $action, ?string $input = PublishInput::class): ?string
{
    return HandleMethod::problem($action->on(Post::class), $input);
}

/** @extends Action<Post, PublishInput> */
abstract class RecordHandler extends Action
{
    public function ability(): string
    {
        return 'update';
    }
}

/** @extends ResourceAction<Post, PublishInput> */
abstract class ResourceHandler extends ResourceAction
{
    public function ability(): string
    {
        return 'create';
    }
}

/** @extends BulkCollectionAction<Post, PublishInput> */
abstract class SelectionHandler extends BulkCollectionAction
{
    public function ability(): string
    {
        return 'update';
    }
}

/** @extends BulkAction<Post, PublishInput> */
abstract class BulkHandler extends BulkAction
{
    public function ability(): string
    {
        return 'update';
    }
}

it('takes the types of the action, fewer parameters and wider types', function (Action|BulkAction|BulkCollectionAction|ResourceAction $action, ?string $input) {
    /**
     * @var Action<Post, PublishInput>|BulkAction<Post, PublishInput>|BulkCollectionAction<Post, PublishInput>|ResourceAction<Post, PublishInput> $action
     * @var class-string<Input>|null $input
     */
    expect(handleProblem($action, $input))->toBeNull();
})->with([
    'the record and the input' => [fn () => new class extends RecordHandler
    {
        public function handle(Post $post, PublishInput $input): ActionResult
        {
            return ActionResult::success("{$post->title} {$input->title}");
        }
    }, PublishInput::class],
    'the record alone' => [fn () => new class extends RecordHandler
    {
        public function handle(Post $post): void {}
    }, PublishInput::class],
    'wider types and an optional parameter' => [fn () => new class extends RecordHandler
    {
        public function handle(Model|User $record, Input $input, int $times = 1): null
        {
            return null;
        }
    }, null],
    'no types' => [fn () => new class extends RecordHandler
    {
        /**
         * @param  mixed  $record
         * @param  mixed  $input
         * @return mixed
         */
        public function handle($record, $input)
        {
            return null;
        }
    }, PublishInput::class],
    'no input for an action on no record' => [fn () => new class extends ResourceHandler
    {
        public function handle(): null
        {
            return null;
        }
    }, null],
    'the selection' => [fn () => new class extends SelectionHandler
    {
        /** @param Collection<int, Post> $posts */
        public function handle(Collection $posts, PublishInput $input): void {}
    }, PublishInput::class],
    'any answer of a bulk action, which nothing reads' => [fn () => new class extends BulkHandler
    {
        public function handle(Post $post): bool
        {
            return $post->save();
        }
    }, PublishInput::class],
]);

it('says what a run gives to a handle() that takes something else', function (Action|BulkAction|BulkCollectionAction|ResourceAction $action, ?string $input, string $problem) {
    /**
     * @var Action<Post, PublishInput>|BulkAction<Post, PublishInput>|BulkCollectionAction<Post, PublishInput>|ResourceAction<Post, PublishInput> $action
     * @var class-string<Input>|null $input
     */
    expect(handleProblem($action, $input))->toBe($problem);
})->with([
    'none' => [fn () => new class extends RecordHandler {}, null, 'has no public handle(), which a run calls. Write `public function handle(Post $post)`.'],
    'a protected one' => [fn () => new class extends ResourceHandler
    {
        protected function handle(): void {}
    }, null, 'has no public handle(), which a run calls. Write `public function handle()`.'],
    'another model' => [fn () => new class extends RecordHandler
    {
        public function handle(User $user, PublishInput $input): void {}
    }, PublishInput::class, 'has a handle() whose $user doesn\'t take the Post that a run gives. Write `public function handle(Post $post, PublishInput $input)`.'],
    'another input' => [fn () => new class extends RecordHandler
    {
        public function handle(Post $post, SignInput $input): void {}
    }, PublishInput::class, 'has a handle() whose $input doesn\'t take the PublishInput that a run gives. Write `public function handle(Post $post, PublishInput $input)`.'],
    'an input that no modal fills' => [fn () => new class extends ResourceHandler
    {
        public function handle(PublishInput $input): void {}
    }, null, 'has a handle() whose $input doesn\'t take the NoInput that a run gives. Write `public function handle()`.'],
    'a parameter more' => [fn () => new class extends SelectionHandler
    {
        /** @param Collection<int, Post> $posts */
        public function handle(Collection $posts, PublishInput $input, string $reason): void {}
    }, PublishInput::class, 'has a handle() that requires $reason, which a run doesn\'t give. Write `public function handle(Collection $records, PublishInput $input)`.'],
    'another answer' => [fn () => new class extends RecordHandler
    {
        public function handle(Post $post): bool
        {
            return $post->save();
        }
    }, NoInput::class, 'has a handle() that returns something else than an ActionResult or null.'],
]);

it('stops the panel at an action that no run can call', function () {
    $posts = new /** @extends Halogen\Resource<Post> */ class extends Resource
    {
        protected string $model = Post::class;

        public function form(Columns $post): Form
        {
            return Form::make([]);
        }

        public function table(Columns $post): Table
        {
            return Table::make([])->recordActions([Hold::class]);
        }
    };

    expect(fn () => app(Declarations::class)->check([$posts]))->toThrow(
        InvalidDeclarations::class,
        'table() recordActions: [hold] has a handle() whose $user doesn\'t take the Post that a run gives. Write `public function handle(Post $post)`.',
    );
});

it('takes the model of the resource that places it, unless it names another', function () {
    $any = new class extends RecordHandler {};
    $ofUsers = new /** @extends Action<User> */ class extends Action
    {
        protected string $model = User::class;

        public function ability(): string
        {
            return 'update';
        }
    };
    $models = fn (BoundActions $actions): array => array_map(fn (BoundAction $action): ?string => $action->handler?->model(), $actions->all());

    expect($models(BoundActions::of([$any::class, $ofUsers::class], Post::class, app())))->toBe([Post::class, User::class]);
});
