<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\ActionResult;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\Definition;
use Halogen\Action\Fail;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Database\Eloquent\Collection;

/** @extends BulkCollectionAction<Post, VisitInput> */
final class Clippings extends BulkCollectionAction
{
    public function ability(): string
    {
        return 'publish';
    }

    public function definition(Definition $action): Definition
    {
        return $action->downloads()->schema(VisitInput::class, fn (Columns $input): array => [TextInput::make($input->url)->required()]);
    }

    /** @param Collection<int, Post> $records */
    public function handle(Collection $records, VisitInput $input): ActionResult
    {
        return match ($input->url) {
            'fail' => throw new Fail('The printer is down.'),
            'none' => ActionResult::none(),
            'told' => ActionResult::danger('Nothing to print.'),
            default => ActionResult::download(response()->streamDownload(fn () => print $records->pluck('title')->join(',').": {$input->url}", 'clippings.txt')),
        };
    }
}
