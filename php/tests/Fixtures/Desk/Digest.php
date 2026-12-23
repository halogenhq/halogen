<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\ActionResult;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\Definition;
use Halogen\Action\Fail;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Form\TextInput;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Database\Eloquent\Collection;

/** @extends BulkCollectionAction<Post, VisitInput> */
final class Digest extends BulkCollectionAction
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'publish';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(VisitInput::class, fn (Columns $input): array => [
            TextInput::make($input->url)->required()->afterStateUpdated(fn (FormState $state) => $state->set($input->url, strtolower((string) $state->get($input->url)))),
        ]);
    }

    public function handle(Collection $records, Input $input): ?ActionResult
    {
        $records->each(fn (Post $post) => $post->forceFill(['title' => "{$input->url} {$post->title}"])->save());

        return match ($input->url) {
            'fail' => throw new Fail('The feed is down.'),
            'quiet' => null,
            default => ActionResult::success("Digest of {$records->count()}."),
        };
    }
}
