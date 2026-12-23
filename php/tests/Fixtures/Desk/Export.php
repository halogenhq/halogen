<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Post, VisitInput> */
final class Export extends Action
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->downloads()->rateLimit(Limit::perMinute(1))
            ->schema(VisitInput::class, fn (Columns $input): array => [TextInput::make($input->url)->required()]);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        return ActionResult::download(response()->streamDownload(fn () => print "{$record->title}: {$input->url}", 'post.txt'));
    }
}
