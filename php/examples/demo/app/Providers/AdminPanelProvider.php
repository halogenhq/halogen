<?php

declare(strict_types=1);

namespace App\Providers;

use App\Admin\AgendaItemResource;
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
use Halogen\Form\FormDefaults;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Illuminate\Http\Request;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->tenant(Publication::class)
            ->formDefaults(FormDefaults::make()->withoutSeconds())
            // The newsroom's zone. A colleague elsewhere reads their own.
            ->timezone('Asia/Ho_Chi_Minh')
            ->timezoneUsing(fn (Request $request): ?string => $request->user()?->timezone)
            ->localeUsing(fn (Request $request): ?string => $request->user()->locale ?? $request->getPreferredLanguage(['en', 'vi']))
            ->translations('en', resource_path('messages/en.json'))
            ->translations('vi', resource_path('messages/vi.json'))
            ->resources([
                PostResource::class,
                CommentResource::class,
                CategoryResource::class,
                TagResource::class,
                MeetupResource::class,
                AgendaItemResource::class,
                VenueResource::class,
                SubscriberResource::class,
                IssueResource::class,
                StaffResource::class,
            ]);
    }
}
