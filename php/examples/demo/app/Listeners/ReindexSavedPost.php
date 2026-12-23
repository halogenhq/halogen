<?php

declare(strict_types=1);

namespace App\Listeners;

use App\Jobs\ReindexPost;
use App\Models\Post;
use App\Models\User;
use Halogen\Events\RecordCreated;
use Halogen\Events\RecordUpdated;

final class ReindexSavedPost
{
    public function handle(RecordCreated|RecordUpdated $event): void
    {
        if ($event->record instanceof Post && $event->panel === 'admin') {
            ReindexPost::dispatch($event->record, User::query()->find($event->actor));
        }
    }
}
