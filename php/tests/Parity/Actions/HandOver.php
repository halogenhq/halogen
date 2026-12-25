<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Actions;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Schema\Width;
use Halogen\Tests\Parity\Post;

/** @extends Action<Post, HandOverInput> */
final class HandOver extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->slideOver()->modalWidth(Width::Lg)
            ->schema(HandOverInput::class, fn (Columns $input): array => [TextInput::make($input->reason)->required()]);
    }

    public function handle(Post $record): null
    {
        return null;
    }
}
