<?php

declare(strict_types=1);

namespace App\Providers;

use App\Admin\Actions\ClearMyDrafts;
use App\Admin\Actions\PurgeCache;
use App\Admin\Actions\RebuildSearchIndex;
use App\Admin\Actions\ResetDemo;
use App\Admin\Assistant\Script;
use App\Admin\Assistant\ScriptGateway;
use App\Admin\Clusters\OperationsCluster;
use App\Admin\Clusters\WebsiteCluster;
use App\Admin\Dashboards\DashboardFilters;
use App\Admin\Desk;
use App\Admin\MeetupResource;
use App\Admin\Pages\ProfilePage;
use App\Admin\Pages\PublicationProfile;
use App\Admin\Pages\RegisterPublication;
use App\Admin\Pages\StaffLogin;
use App\Admin\PersonaRoles;
use App\Admin\PostResource;
use App\Admin\Widgets\PostsPerWeek;
use App\Admin\Widgets\WriterFees;
use App\Documents\FeeStatement;
use App\Events\PostPublished;
use App\Events\PostWithdrawn;
use App\ForgeRenderer;
use App\Models\Meetup;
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
use Halogen\Backup\Backup;
use Halogen\Barcodes\Barcodes;
use Halogen\Colors;
use Halogen\Discussions\DiscussionReason;
use Halogen\Documents\Documents;
use Halogen\Eloquent\Columns;
use Halogen\EmailTexts\EmailTexts;
use Halogen\FeatureFlags\FeatureFlags;
use Halogen\Form\FormDefaults;
use Halogen\HeadlineNotice\HeadlineNotice;
use Halogen\Health\Health;
use Halogen\Maps\Maps;
use Halogen\Mcp\Mcp;
use Halogen\MediaLibrary\MediaLibrary;
use Halogen\Navigation\MenuItem;
use Halogen\Navigation\NavigationGroup;
use Halogen\Navigation\NavigationItem;
use Halogen\Operations\Operations;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Permissions\Permissions;
use Halogen\Permissions\RoleResource;
use Halogen\Redirects\Redirects;
use Halogen\Resource;
use Halogen\ResourceAdditions;
use Halogen\Schema\Icon;
use Halogen\Schema\IconAlias;
use Halogen\Schema\SubNavigationPosition;
use Halogen\Signature\Signatures;
use Halogen\Tags\TagsPlugin;
use Halogen\ThemeColor;
use Halogen\Translatable\Translatable;
use Halogen\Webhooks\Sender;
use Halogen\Webhooks\Webhooks;
use Illuminate\Http\Request;
use Laravel\Ai\Ai;
use Laravel\Ai\Contracts\Providers\TextProvider;
use Themes\Forge\ForgeTheme;

final class AdminPanelProvider extends PanelProvider
{
    /** What the assistant and the staff's AI clients read of how the newsroom works. */
    private const string WORKFLOW = "A post goes from a writer's draft to review, where an editor takes it on, then to ready, and only an editor publishes it.";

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
            // Staff tell a laptop's newsroom from the public one, which wears no badge.
            ->environmentIndicator()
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
            // Staff work in shared newsrooms, and leave their desks for interviews.
            ->idleTimeout(1800)
            ->loginLifetime(12 * 3600)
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
            // A link to a post opens this list and not the archive's, so it comes before what the directory holds.
            ->resources([PostResource::class])
            ->discover(app_path('Admin'))
            // Writers attach photos straight from their cameras, which a save over the server's 16 MB refuses.
            ->errorNotification(413, 'Too large to save', 'Images must be under 16 MB: export a smaller one and try again')
            // Browsers keep no copy of a logged-in user's pages.
            ->authMiddleware(['cache.headers:private;no_store'])
            ->accessTokens()
            // A script on a colleague's machine has no metadata document.
            ->oauth(OAuthServer::make()->dynamicClientRegistration())
            ->api(Api::make())
            ->mcp(Mcp::make()->instructions(self::WORKFLOW)->action(PurgeCache::class))
            // Staff ask it about the newsroom in their own words, and approve each write that it proposes. Without a provider, the
            // script answers its few questions, so local runs and CI need no key.
            ->assistant(Assistant::make()
                ->providerUsing(fn (User $user): TextProvider => is_string($name = config('services.assistant.provider')) ? Ai::textProvider($name) : ScriptGateway::provider($user->role))
                ->suggestionsUsing(fn (User $user): array => array_map(__(...), Script::read()->suggestions($user->role)))
                ->instructions(self::WORKFLOW)
                ->widget(PostsPerWeek::class)
                // A screen shows the fees to the staff who may read them, as the dashboard does.
                ->widget(WriterFees::make()->visibleFor('viewFee', Post::class), DashboardFilters::class)
                ->shareScreensFor('share-screens')
                ->dailyTokenBudget(50_000))
            // A saved screen keeps its queries alone, which each viewer's own reads fill.
            ->screens()
            ->databaseNotifications()
            ->savedViews()
            ->dashboardLayouts()
            // A writer's abandoned drafts keep their photos for a day.
            ->maxPendingUploadBytes(64 * 1024 * 1024)
            ->contentSecurityPolicyReportToPanel()
            ->broadcasting()
            ->readinessRoute()
            // An editor opens the posts from a link many times a day, so a deploy with `INERTIA_SSR_ENABLED` sends the rows with
            // the page.
            ->ssr()
            ->discussions('name', 'email')
            // A writer away from the panel hears that the desk asks for them. A reply waits under the bell.
            ->discussionMail(DiscussionReason::Mention)
            ->discussionMutes()
            ->collaborationDrafts()
            // The mailing service picks up a workbook of readers' addresses the day it's exported.
            ->exportsRetention(2)
            ->activityLog()
            ->activityLogPageFor('view-activity')
            ->activityLogExportFor('export-activity')
            // The annual review looks back one year.
            ->activityLogRetention(365)
            // Each role works at one or two desks, and few open Administration.
            ->navigationGroups([
                NavigationGroup::make(Desk::Newsroom)->icon(Icon::Newspaper)->collapsible(),
                NavigationGroup::make(Desk::Events)->icon(Icon::CalendarDays)->collapsible(),
                NavigationGroup::make(Desk::Audience)->icon(Icon::Mail)->collapsible(),
                NavigationGroup::make(Desk::Administration)->icon(Icon::Settings)->collapsed(),
            ])
            ->navigationItems([
                NavigationItem::make('New post')
                    ->urlUsing(fn (): string => PostResource::createUrl())
                    ->icon(Icon::FilePlus)
                    ->group(Desk::Newsroom)
                    ->sort(1)
                    ->visibleFor('create', Post::class),
                NavigationItem::make('Analytics')
                    ->url('https://analytics.google.com/')
                    ->openUrlInNewTab()
                    ->icon(Icon::ChartLine)
                    ->group(Desk::Administration)
                    ->visibleFor('view-analytics'),
                NavigationItem::make('Activity')
                    ->urlUsing(fn (): string => ActivityLog::url())
                    ->icon(Icon::Activity)
                    ->group(Desk::Administration)
                    ->visibleFor('view-activity'),
            ])
            ->plugins([
                // A post whose headline changes keeps its old address. Both titles share the website, so either one's editors see them all.
                Redirects::make()->owner(Post::class)->missingPages()->acrossTenants()->cluster(WebsiteCluster::class),
                HeadlineNotice::make(PostResource::class)->navigationGroup(Desk::Administration->name),
                // Health and Backups are items of their own, so that the sidebar counts what fails.
                Health::make()->navigationGroup(Desk::Administration->name),
                Backup::make()->timeout(1800)->navigationGroup(Desk::Administration->name),
                Operations::make()->cluster(OperationsCluster::class)->queues(['backups'])->finishedJobs()->tasks([RebuildSearchIndex::class])->scheduleMonitor(),
                // One provider sends the newsletter of both titles, and the same editors run both, so either one's see all its calls.
                Webhooks::make()
                    ->events([PostPublished::class, PostWithdrawn::class])
                    ->senders([Sender::make('newsletter')->label('Newsletter provider')->eventAt('type')->searchableAt(['email'])])
                    ->acrossTenants()
                    ->cluster(OperationsCluster::class),
                // What the editor-in-chief opens to the writers one at a time.
                FeatureFlags::make()->featureScope((new Columns(User::class))->email)->cluster(OperationsCluster::class),
                Permissions::make()->superAdmin(PersonaRoles::EDITOR_IN_CHIEF)->navigationGroup(Desk::Administration->name),
                // The writers' fee statements that the admins opened or sent, each as the writer got it.
                Documents::make()->documents([FeeStatement::class])->navigationGroup(Desk::Administration->name),
                // Both titles share the meetups, so they share the photos and the topics too.
                MediaLibrary::make()->navigationGroup(Desk::Events->name)->navigationLabel('Photos')->preview('thumb')->properties(MeetupResource::photoTexts())->acrossTenants(),
                // The community team words the email that confirms a reader's address, for each title.
                EmailTexts::make()->tenantTexts()->navigationGroup(Desk::Audience->name),
                Maps::make(),
                // The QR code on a meetup's page.
                Barcodes::make(),
                // The venue's caretaker signs on the organiser's tablet that the room is back in good order, and the picture stays
                // on the private disk.
                Signatures::make()->disk('local')->owner(Meetup::class),
                TagsPlugin::make()->sharedTypes('topic'),
                Translatable::make(),
            ])
            ->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions): ?ResourceAdditions => match (true) {
                // The editor-in-chief's assistant and AI clients say who may do what. Every other plugin's records stay closed to AI.
                $resource instanceof RoleResource => $additions->openToAi(),
                default => null,
            })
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
                AssetModule::make($renderer->extensions())->components(['NextMeetup']),
            ]);
    }
}
