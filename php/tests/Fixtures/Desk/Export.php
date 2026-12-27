<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Cache\RateLimiting\Limit;

/** @extends Action<Post, VisitInput> */
final class Export extends Action
{
    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->downloads()->rateLimit(Limit::perMinute(1))->extraFooterAction(Proof::class)
            ->schema(VisitInput::class, fn (Columns $input): array => [TextInput::make($input->url)->required()]);
    }

    public function handle(Post $record, VisitInput $input): ActionResult
    {
        return ActionResult::download(response()->streamDownload(fn () => print "{$record->title}: {$input->url}", 'post.txt'));
    }
}
