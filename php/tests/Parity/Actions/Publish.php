<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Actions;

use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Tests\Parity\Post;

/** @extends Action<Post, PublishInput> */
final class Publish extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->color(Color::Success)
            ->requiresConfirmation()
            ->modalHeading('Publish the post')
            ->modalDescription('Readers see it at once.')
            ->modalSubmitActionLabel('Publish now')
            ->modalIcon(Icon::Send)
            ->schema(PublishInput::class, fn (Columns $input): array => [DateTimePicker::make($input->published_at)->label('Publish at')]);
    }

    public function handle(Post $record): null
    {
        return null;
    }
}
