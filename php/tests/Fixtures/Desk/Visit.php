<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Fail;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Tests\Fixtures\Models\Post;

/** @extends Action<Post, VisitInput> */
final class Visit extends Action
{
    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(VisitInput::class, fn (Columns $input): array => [TextInput::make($input->url)->required()]);
    }

    public function handle(Post $record, VisitInput $input): ActionResult
    {
        [$kind, $url] = explode('|', $input->url, 2);

        return match ($kind) {
            'external' => ActionResult::none()->redirectExternal($url),
            'tab' => ActionResult::success('Opened.')->redirect($url)->openInNewTab(),
            'fail' => throw new Fail($url),
            'refuse' => abort(409, $url),
            'break' => throw new \RuntimeException($url),
            default => ActionResult::none()->redirect($url),
        };
    }
}
