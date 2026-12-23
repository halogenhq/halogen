<?php

declare(strict_types=1);

namespace App\Listeners;

use App\Admin\PostResource;
use App\Models\Post;
use Halogen\Events\RecordCreated;
use Halogen\Events\RecordUpdated;
use Halogen\Notification;
use Halogen\NotificationAction;
use Halogen\Schema\Icon;

/** A staff member hears that they review a post, unless they chose themselves. */
final class NotifyReviewer
{
    public function handle(RecordCreated|RecordUpdated $event): void
    {
        $post = $event->record;
        if (! $post instanceof Post || ! isset($event->changes['reviewer_id']) || $post->reviewer === null || $post->reviewer->id === $event->actor) {
            return;
        }
        $review = NotificationAction::make(fn (): string => __('Review now'))
            ->url(PostResource::indexUrl(['action' => 'publish', 'record' => $post->id]))
            ->markAsRead();

        PostResource::about($post, Notification::make(fn (): string => __('You review a post'))->icon(Icon::Newspaper), $review)->queueToDatabase($post->reviewer);
    }
}
