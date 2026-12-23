<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Actions;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Schema\Width;
use Halogen\Tests\Parity\Post;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Post, HandOverInput> */
final class HandOver extends Action
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->slideOver()->modalWidth(Width::Lg)
            ->schema(HandOverInput::class, fn (Columns $input): array => [TextInput::make($input->reason)->required()]);
    }

    public function handle(Model $record, Input $input): ?ActionResult
    {
        return null;
    }
}
