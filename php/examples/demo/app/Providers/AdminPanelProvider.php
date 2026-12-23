<?php

declare(strict_types=1);

namespace App\Providers;

use App\Admin\Actions\ClearMyDrafts;
use App\Admin\CategoryResource;
use App\Admin\CommentResource;
use App\Admin\Dashboards\AdminDashboard;
use App\Admin\Dashboards\AudienceDashboard;
use App\Admin\Desk;
use App\Admin\IssueResource;
use App\Admin\MeetupResource;
use App\Admin\Pages\ProfilePage;
use App\Admin\Pages\SettingsPage;
use App\Admin\PostResource;
use App\Admin\StaffResource;
use App\Admin\SubscriberResource;
use App\Admin\TagResource;
use App\Admin\VenueResource;
use App\Models\Post;
use App\Models\Publication;
use App\Models\User;
use Halogen\Accounts\AppAuthentication;
use Halogen\Accounts\EmailAuthentication;
use Halogen\Accounts\MultiFactorAuthentication;
use Halogen\ActivityLog\ActivityLog;
use Halogen\AssetModule;
use Halogen\Form\FormDefaults;
use Halogen\Navigation\MenuItem;
use Halogen\Navigation\NavigationGroup;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\Icon;
use Halogen\Schema\SubNavigationPosition;
use Illuminate\Http\Request;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->tenant(Publication::class)
            ->userNameUsing(fn (User $user): string => "{$user->name} ({$user->role->label()})")
            ->userAvatarUsing(fn (User $user): ?string => $user->avatarUrl())
            ->passwordReset()
            ->emailVerification()
            ->profile(ProfilePage::class)
            ->accountDeletionFor('delete-own-account')
            ->multiFactorAuthentication(MultiFactorAuthentication::make()
                ->app(AppAuthentication::make()->recoverable())
                ->email(EmailAuthentication::make())
                ->passkeys()
                ->requiredFor('requires-multi-factor-authentication'))
            ->passkeyLogin()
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
                VenueResource::class,
                SubscriberResource::class,
                IssueResource::class,
                StaffResource::class,
            ])
            ->pages([AdminDashboard::class, AudienceDashboard::class, SettingsPage::class])
            ->databaseNotifications()
            ->broadcasting()
            // The mailing service picks up a workbook of readers' addresses the day it's exported.
            ->exportsRetention(2)
            ->activityLog()
            ->activityLogPageFor('view-activity')
            // The annual review looks back one year.
            ->activityLogRetention(365)
            // Each role works at one or two desks, and few open Administration.
            ->navigationGroups([
                NavigationGroup::make(Desk::Newsroom->value)->icon(Icon::Newspaper)->collapsible(),
                NavigationGroup::make(Desk::Events->value)->icon(Icon::CalendarDays)->collapsible(),
                NavigationGroup::make(Desk::Audience->value)->icon(Icon::Mail)->collapsible(),
                NavigationGroup::make(Desk::Administration->value)->icon(Icon::Settings)->collapsed(),
            ])
            ->navigationItems([
                NavigationItem::make('New post')
                    ->urlUsing(fn (): string => PostResource::createUrl())
                    ->icon(Icon::FilePlus)
                    ->group(Desk::Newsroom->value)
                    ->sort(1)
                    ->visibleFor('create', Post::class),
                NavigationItem::make('Analytics')
                    ->url('https://analytics.google.com/')
                    ->openUrlInNewTab()
                    ->icon(Icon::ChartLine)
                    ->group(Desk::Administration->value)
                    ->visibleFor('view-analytics'),
                NavigationItem::make('Activity')
                    ->urlUsing(fn (): string => ActivityLog::url())
                    ->icon(Icon::Activity)
                    ->group(Desk::Administration->value)
                    ->visibleFor('view-activity'),
            ])
            ->userMenuItems([MenuItem::action(ClearMyDrafts::class)])
            // It leaves an editor's form and its aside the window's width beside the sidebar.
            ->subNavigationPosition(SubNavigationPosition::Top)
            ->assetModules([
                AssetModule::make('/build/halogen-extensions/extensions.js')->components(['MapPicker', 'LocationColumn', 'LocationEntry', 'NextMeetup']),
            ]);
    }
}
