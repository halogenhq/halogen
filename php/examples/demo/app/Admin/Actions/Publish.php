<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Admin\PostResource;
use App\Enums\Stage;
use App\Models\Post;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\Key;
use Halogen\Action\KeyBinding;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Notification;
use Halogen\NotificationAction;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\Auth;

/** @extends Action<Post, PublishInput> */
final class Publish extends Action
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'publish';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Publish'))
            ->pastLabel(__('Published'))
            ->color(Color::Primary)
            ->requiresConfirmation()
            ->modalDescriptionUsing(fn (Post $post): string => __('Readers see “:title” on the website.', ['title' => $post->title]))
            // Alt and Shift with P, which a field's typing never presses.
            ->keyBindings(KeyBinding::make(Key::P)->alt()->shift())
            ->schema(PublishInput::class, fn (Columns $input): array => [
                DateTimePicker::make($input->published_at)
                    ->label(__('Publish at'))
                    ->minDate(Carbon::parse('2019-04-01'))
                    ->helperText(__('The date readers see, now if empty. To publish later, choose Schedule instead.')),
            ])
            ->visibleUsing(fn (Post $post): bool => ! $post->published)
            ->requiresVersion()
            ->extraFooterAction(SchedulePost::class);
    }

    /** It counts as a save, so an edit form opened before it is stale. */
    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill([
            'stage' => Stage::Ready,
            'published' => true,
            'published_at' => $input->published_at ?? now(),
            'lock_version' => $record->lock_version + 1,
        ])->save();

        $author = $record->user;
        if ($author !== null && ! $author->is(Auth::user())) {
            $published = PostResource::about($record, Notification::make(fn (): string => __('Published'))->status(Status::Success)->icon(Icon::Send));
            $published->sendToDatabase($author);
            $published->broadcast($author);
        }

        return ActionResult::notify(
            Notification::make(__('Published.'))
                ->body($record->title)
                ->status(Status::Success)
                ->persistent()
                ->actions([NotificationAction::make(__('View post'))->url(PostResource::viewUrl($record))]),
        );
    }
}
