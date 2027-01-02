<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Key;
use Halogen\Action\KeyBinding;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\TextInput;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\Status;

/** @extends Action<Post, PublishInput> */
final class Publish extends Action
{
    public function ability(): string
    {
        return 'publish';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->requiresConfirmation()
            ->authorizationTooltip()
            ->visibleUsing(fn (Post $post): bool => $post->status !== Status::Published)
            ->disabledUsing(fn (Post $post): bool => $post->title === 'Locked')
            ->tooltipUsing(fn (Post $post): ?string => $post->title === 'Locked' ? 'The title is locked.' : null)
            ->modalHeadingUsing(fn (Post $post): string => "Publish {$post->title}")
            ->modalDescriptionUsing(fn (Post $post): string => "Readers will see “{$post->title}”.")
            ->fillUsing(fn (Post $post): PublishInput => new PublishInput(null, $post->title))
            ->schema(PublishInput::class, fn (Columns $input): array => [
                DateTimePicker::make($input->published_at),
                TextInput::make($input->title)->required()->maxLength(120),
            ])
            ->keyBindings(KeyBinding::make(Key::P)->primary()->shift())
            ->extraFooterAction(Schedule::class);
    }

    public function handle(Post $record, PublishInput $input): ActionResult
    {
        $record->forceFill(['status' => Status::Published, 'published_at' => $input->published_at ?? now(), 'title' => $input->title])->save();

        return ActionResult::success('Published.')->data($record->id);
    }
}
