<?php

declare(strict_types=1);

namespace App\Providers;

use App\Admin\CategoryResource;
use App\Admin\CommentResource;
use App\Admin\IssueResource;
use App\Admin\MeetupResource;
use App\Admin\PostResource;
use App\Admin\StaffResource;
use App\Admin\SubscriberResource;
use App\Admin\TagResource;
use App\Admin\VenueResource;
use App\Models\Publication;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->tenant(Publication::class)
            ->resources([
                PostResource::class,
                CommentResource::class,
                CategoryResource::class,
                TagResource::class,
                MeetupResource::class,
                VenueResource::class,
                SubscriberResource::class,
                IssueResource::class,
                StaffResource::class,
            ]);
    }
}
