<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

use Halogen\Mcp\Mcp;
use Halogen\MediaLibrary\MediaLibrary;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Illuminate\Support\Facades\Gate;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

final class AdminPanelProvider extends PanelProvider
{
    public function register(): void
    {
        $this->booting(function (): void {
            Gate::define('open-admin', fn (Member $user): bool => true);
            Gate::policy(Media::class, MediaPolicy::class);
        });
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->localeUsing(fn (): string => app()->getLocale())
            ->activityLog()
            ->databaseNotifications()
            ->accessTokens()
            ->mcp(Mcp::make())
            ->resources([MeetupResource::class, TalkResource::class])
            ->plugins([MediaLibrary::make()->preview('thumb')->navigationGroup('Content')]);
    }
}
