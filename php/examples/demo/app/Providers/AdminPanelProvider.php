<?php

declare(strict_types=1);

namespace App\Providers;

use App\Admin\Actions\ClearMyDrafts;
use App\Admin\Actions\PurgeCache;
use App\Admin\Actions\ResetDemo;
use App\Admin\AgendaItemResource;
use App\Admin\ArchivedPostResource;
use App\Admin\Assistant\Script;
use App\Admin\Assistant\ScriptGateway;
use App\Admin\CategoryResource;
use App\Admin\Clusters\WebsiteCluster;
use App\Admin\CommentResource;
use App\Admin\Dashboards\AdminDashboard;
use App\Admin\Dashboards\AudienceDashboard;
use App\Admin\Dashboards\DashboardFilters;
use App\Admin\DeliveryResource;
use App\Admin\Desk;
use App\Admin\IssueResource;
use App\Admin\IssueTranslations;
use App\Admin\MediaResource;
use App\Admin\MeetupResource;
use App\Admin\Pages\ProfilePage;
use App\Admin\Pages\PublicationProfile;
use App\Admin\Pages\RegisterPublication;
use App\Admin\Pages\SettingsPage;
use App\Admin\Pages\StaffLogin;
use App\Admin\PostResource;
use App\Admin\StaffResource;
use App\Admin\SubscriberResource;
use App\Admin\TagResource;
use App\Admin\VenueResource;
use App\Admin\Widgets\PostsPerWeek;
use App\Admin\Widgets\WriterFees;
use App\ForgeRenderer;
use App\Models\Post;
use App\Models\Publication;
use App\Models\User;
use Halogen\Accounts\AppAuthentication;
use Halogen\Accounts\EmailAuthentication;
use Halogen\Accounts\MultiFactorAuthentication;
use Halogen\Accounts\SocialProvider;
use Halogen\ActivityLog\ActivityLog;
use Halogen\Ai\OAuthServer;
use Halogen\Api\Api;
use Halogen\AssetModule;
use Halogen\Assistant\Assistant;
use Halogen\Colors;
use Halogen\Discussions\DiscussionReason;
use Halogen\EnvironmentIndicator;
use Halogen\Form\FormDefaults;
use Halogen\Mcp\Mcp;
use Halogen\Navigation\MenuItem;
use Halogen\Navigation\NavigationGroup;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Redirects\Redirect;
use Halogen\Redirects\RedirectResource;
use Halogen\Redirects\Redirects;
use Halogen\Resource;
use Halogen\ResourceAdditions;
use Halogen\Schema\Icon;
use Halogen\Schema\IconAlias;
use Halogen\Schema\SubNavigationPosition;
use Halogen\Security\Directive;
use Halogen\Table\TextColumn;
use Halogen\ThemeColor;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;
use Laravel\Ai\Ai;
use Laravel\Ai\Contracts\Providers\TextProvider;
use Themes\Forge\ForgeTheme;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        $renderer = ForgeRenderer::chosen();

        return Panel::make('admin')
            ->renderer($renderer->renderer())
            ->accessFor('view-panel')
            ->tenant(Publication::class)
            ->tenantRegistration(RegisterPublication::class)
            ->tenantProfile(PublicationProfile::class)
            ->brandLogo('/logo.svg')
            ->darkModeBrandLogo('/logo-dark.svg')
            ->brandLogoHeight('2rem')
            // The anvil alone, where the sidebar collapsed to its icons has no room for the wordmark.
            ->brandLogoCollapsed('/logo-mark.svg')
            ->favicon('/favicon.ico')
            // Staff add the panel to their phones' home screens, where it opens as an app in the page's colors.
            ->touchIcon('/apple-touch-icon.png')
            ->manifest()
            // The sections' swatches, as the theme's chart colors draw their series, and the logo's color, which
            // draws the meetups on their calendar.
            ->colors(Colors::make()->register('teal', '#1d9999')->register('orange', '#d27908')->register('chlorine', '#c9f31d'))
            ->themeColor(ThemeColor::make('#fafaf9')->dark('#10110f'))
            // Staff tell a laptop's newsroom from the public deployment, the one that runs in production, where a visitor
            // reads that it's the demo.
            ->environmentIndicatorUsing(fn (string $environment): EnvironmentIndicator => $environment === 'production' ? EnvironmentIndicator::make('Demo') : EnvironmentIndicator::of($environment))
            // The way home in the sidebar wears the anvil of the magazine's logo, in the line of the panel's other icons.
            ->icon(IconAlias::DashboardNavigationItem, Icon::Anvil)
            ->userNameUsing(fn (User $user): string => "{$user->name} ({$user->role->label()})")
            ->userAvatarUsing(fn (User $user): ?string => $user->avatarUrl())
            ->login(StaffLogin::class)
            ->passwordReset()
            ->emailVerification()
            ->profile(ProfilePage::class)
            ->emailChangeVerification()
            ->impersonation()
            ->socialLogin([SocialProvider::make('github')])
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
            ->translations('en', base_path('../../../examples/forge/lang/overrides/en.json'))
            ->translations('vi', base_path('../../../examples/forge/lang/overrides/vi.json'))
            // The newsletter goes out in both.
            ->contentLocale('en', 'English')
            ->contentLocale('vi', 'Vietnamese')
            ->translationDriver(IssueTranslations::class)
            ->resources([
                PostResource::class,
                ArchivedPostResource::class,
                MediaResource::class,
                CommentResource::class,
                CategoryResource::class,
                TagResource::class,
                MeetupResource::class,
                AgendaItemResource::class,
                VenueResource::class,
                SubscriberResource::class,
                IssueResource::class,
                DeliveryResource::class,
                StaffResource::class,
            ])
            ->pages([AdminDashboard::class, AudienceDashboard::class, SettingsPage::class])
            // Writers attach photos straight from their cameras, which a save over the server's 16 MB refuses.
            ->errorNotification(413, 'Too large to save', 'Images must be under 16 MB: export a smaller one and try again')
            // Browsers keep no copy of a logged-in user's pages.
            ->authMiddleware(['cache.headers:private;no_store'])
            ->accessTokens()
            // A script on a colleague's machine has no metadata document.
            ->oauth(OAuthServer::make()->dynamicClientRegistration())
            ->api(Api::make())
            ->mcp(Mcp::make()->action(PurgeCache::class))
            // Staff ask it about the newsroom in their own words, and approve each write that it proposes. Without a provider, the
            // script answers its few questions, so local runs and CI need no key.
            ->assistant(Assistant::make()
                ->providerUsing(fn (User $user): TextProvider => is_string($name = config('services.assistant.provider')) ? Ai::textProvider($name) : ScriptGateway::provider($user->role))
                ->suggestionsUsing(fn (User $user): array => Script::read()->suggestions($user->role))
                ->instructions("A post goes from a writer's draft to review, where an editor takes it on, then to ready, and only an editor publishes it.")
                ->widget(PostsPerWeek::class)
                // A screen shows the fees to the staff who may read them, as the dashboard does.
                ->widget(WriterFees::make()->visibleFor('viewFee', Post::class), DashboardFilters::class)
                ->shareScreensFor('share-screens')
                ->dailyTokenBudget(50_000))
            // A saved screen keeps its queries alone, which each viewer's own reads fill.
            ->screens()
            ->databaseNotifications()
            ->savedViews()
            // A writer's abandoned drafts keep their photos for a day.
            ->maxPendingUploadBytes(64 * 1024 * 1024)
            // The venues' map draws them.
            ->contentSecurityPolicy(Directive::ImgSrc, ['https://tile.openstreetmap.org'])
            ->contentSecurityPolicyReportToPanel()
            ->broadcasting()
            ->readinessRoute()
            // An editor opens the posts from a link many times a day, so a deploy with `INERTIA_SSR_ENABLED` sends the rows with
            // the page.
            ->ssr()
            ->discussions('name', 'email')
            // A writer away from the panel hears that the desk asks for them. A reply waits under the bell.
            ->discussionMail(DiscussionReason::Mention)
            ->collaborationDrafts()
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
            // The plugin keeps the old links of the posts. Its pages join the website's settings.
            ->plugins([Redirects::make(PostResource::class)->cluster(WebsiteCluster::class)])
            // Only the magazine reads its posts, so it gives the plugin's list their column.
            ->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions): ?ResourceAdditions => $resource instanceof RedirectResource ? $additions->addColumns([
                TextColumn::loaded('post', self::titlesOfLinks(...))->label(__('Post'))->placeholder(__('Added by an editor'))->toggleableHiddenByDefault(),
            ]) : null)
            ->userMenuItems([
                MenuItem::make('Style guide')->url('/style-guide')->openUrlInNewTab()->icon(Icon::BookOpen)->visibleFor('view-style-guide'),
                // Writers pitch and draft in the contributors' portal, which their session opens as it is.
                MenuItem::make('Contributor portal')->url('/write')->icon(Icon::PenLine)->visibleFor('view-portal'),
            ])
            // Writers start their pitches over, apart from the links above.
            ->userMenuItems([
                MenuItem::action(ClearMyDrafts::class), ...config('services.demo.reset_command') === null ? [] : [MenuItem::action(ResetDemo::class)],
            ])
            // It leaves an editor's form and its aside the window's width beside the sidebar.
            ->subNavigationPosition(SubNavigationPosition::Top)
            // The month grid and the map need utilities that no component of the renderer uses.
            ->theme($renderer->theme())
            ->themePreset(ForgeTheme::make())
            ->assetModules([
                AssetModule::make($renderer->extensions())->components(['MapPicker', 'LocationColumn', 'LocationEntry', 'NextMeetup']),
            ]);
    }

    /**
     * @param  Collection<int, Redirect>  $redirects
     * @return array<int, mixed>
     */
    private static function titlesOfLinks(Collection $redirects): array
    {
        $titles = DB::table('posts')->whereIn('id', $redirects->pluck('post_id')->filter())->pluck('title', 'id');

        return $redirects->mapWithKeys(fn (Redirect $redirect): array => [$redirect->id => $titles[$redirect->post_id] ?? null])->all();
    }
}
