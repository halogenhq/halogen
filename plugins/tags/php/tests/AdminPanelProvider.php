<?php

declare(strict_types=1);

namespace Halogen\Tags\Tests;

use Halogen\Authorization\PolicyAbility;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Tags\TagsPlugin;
use Illuminate\Support\Facades\Gate;
use Spatie\Tags\Tag;

final class AdminPanelProvider extends PanelProvider
{
    public function register(): void
    {
        $this->booting(function (): void {
            Gate::define('open-admin', fn (Member $user): bool => true);
            Gate::policy(Tag::class, TagPolicy::class);
        });
    }

    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->authorizeUsing(fn (Member $user, PolicyAbility $ability): ?bool => $user->name === 'Cleo' && $ability->name === 'TagPolicy::create' ? false : null)
            ->localeUsing(fn (): string => app()->getLocale())
            ->activityLog()
            ->databaseNotifications()
            ->accessTokens()
            ->mcp(Mcp::make())
            ->resources([MeetupResource::class, TopicResource::class, LabelResource::class])
            ->plugins([TagsPlugin::make()]);
    }
}
