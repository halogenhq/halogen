<?php

declare(strict_types=1);

use Halogen\Action\Definition;
use Halogen\AssetModule;
use Halogen\Dashboard;
use Halogen\Declarations;
use Halogen\Export\Exporter;
use Halogen\Http\AssetModules;
use Halogen\InvalidDeclarations;
use Halogen\Navigation\MenuItem;
use Halogen\Navigation\NavigationItem;
use Halogen\Navigation\NavigationProblems;
use Halogen\Panel;
use Halogen\PanelResources;
use Halogen\Plugin;
use Halogen\Schema\DatabaseNotificationsPosition;
use Halogen\SettingProblems;
use Halogen\Tests\Fixtures\Academy\Lesson;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Admin\UserResource;
use Halogen\Tests\Fixtures\Campus\CampusCourses;
use Halogen\Tests\Fixtures\Campus\CampusLessons;
use Halogen\Tests\Fixtures\Campus\LessonDashboard;
use Halogen\Tests\Fixtures\Dashboards\DeskDashboard;
use Halogen\Tests\Fixtures\Dashboards\Faulty\BrokenDashboard;
use Halogen\Tests\Fixtures\Dashboards\NewsroomDashboard;
use Halogen\Tests\Fixtures\Dashboards\ReportsDashboard;
use Halogen\Tests\Fixtures\Dashboards\Visitors;
use Halogen\Tests\Fixtures\Depot\DepotIssue;
use Halogen\Tests\Fixtures\Depot\Faulty\BrokenOrderResource;
use Halogen\Tests\Fixtures\Depot\Order;
use Halogen\Tests\Fixtures\Depot\StockDashboard;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Plugins\Redirects;
use Halogen\Tests\Fixtures\Radio\ParcelResource;
use Halogen\Tests\Fixtures\Radio\RadioDashboard;
use Halogen\Tests\Fixtures\Studio\AboutPage;
use Halogen\Tests\Fixtures\Studio\CalendarPage;
use Halogen\Tests\Fixtures\Studio\Faulty\BoardPage;
use Halogen\Tests\Fixtures\Studio\Faulty\CreditedResource;
use Halogen\Tests\Fixtures\Studio\Faulty\DatesPage;
use Halogen\Tests\Fixtures\Studio\Faulty\NotesPage;
use Halogen\Tests\Fixtures\Studio\Faulty\ReleasePage;
use Halogen\Tests\Fixtures\Studio\PurgeCache;
use Halogen\Tests\Fixtures\Studio\SettingsPage;
use Halogen\Tests\Fixtures\Studio\SiteCluster;
use Halogen\Tests\Fixtures\Studio\SketchResource;
use Halogen\Tests\Fixtures\Studio\StoryResource;
use Halogen\Tests\StudioTestCase;
use Halogen\Transfers\TransferProblems;

uses(StudioTestCase::class);

/** @return list<string> */
function panelProblems(Panel $panel): array
{
    $definition = $panel->definition();
    $resources = PanelResources::build($definition, app());
    try {
        app(Declarations::class)->check($resources, $definition, [...NavigationProblems::of($definition, $resources), ...(new AssetModules($definition))->problems()]);
    } catch (InvalidDeclarations $invalid) {
        return array_map(fn (string $problem): string => str_replace(['Halogen\Tests\Fixtures\Studio\\', 'Halogen\Tests\Fixtures\Admin\\', 'Halogen\Tests\Fixtures\Dashboards\\'], '', $problem), $invalid->problems);
    }

    return [];
}

it('lists what keeps a page from its place, its form or its handlers', function () {
    $panel = Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin')->pages([ReleasePage::class, NotesPage::class, BoardPage::class]);

    expect(panelProblems($panel))->toBe([
        'Faulty\ReleasePage::navigationGroup() does nothing in the cluster SiteCluster, whose own item takes the group.',
        'Faulty\ReleasePage::ability() asks for the ability [open-releases], which no gate has. Define it with `Gate::define()`.',
        'Faulty\ReleasePage::headerActions(): two actions are [purge-cache]. Give one a name() of its own.',
        'Faulty\ReleasePage::submitAbility() asks for the ability [release], which no gate has. Define it with `Gate::define()`.',
        'Faulty\ReleasePage::form(): FileEntry [cover] shows files of a private disk, whose links go to those who may view the record that holds them. A page has none.',
        'Faulty\ReleasePage::form(): TextInput [version] asks for the ability [see-version], which no gate has. Define it with `Gate::define()`.',
        "Faulty\NotesPage::form(): only the form of a resource's create and edit pages, and that of a FormPage, runs actions on what it holds. Remove them.",
        'Faulty\NotesPage::form(): [notes] runs afterStateUpdated(), and the page saves nothing. Extend FormPage.',
        'Faulty\BoardPage::component() names [Halogen/Dashboard]. Give the name that the host registers its component under, outside `Halogen/`.',
        'Faulty\BoardPage::handlers(): [actions] is no place under the page: name it in kebab case, and not `actions`.',
        'Faulty\BoardPage::handlers(): [moveCard] is no place under the page: name it in kebab case, and not `actions`.',
        'Faulty\BoardPage::handlers(): Faulty\ReleaseData has no __invoke().',
    ]);
});

it('says what a page gives to a method that takes something else', function () {
    $panel = Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin')->resources([CreditedResource::class])->pages([DatesPage::class]);

    expect(panelProblems($panel))->toBe([
        'Faulty\DatesPage has a submit() whose $settings doesn\'t take the ReleaseData that a save gives. Write `public function submit(ReleaseData $data)`.',
        'Faulty\DatesPage has a redirectUrl() that returns something else than string or null.',
        'Faulty\CreditsPage has a mount() whose $user doesn\'t take the Post that the page gives. Write `public function mount(Post $post)`.',
        'Faulty\CreditsPage has a heading() that requires $byline, which the page doesn\'t give. Write `public function heading(Post $post, ReleaseData $data)`.',
        'Faulty\CreditsPage has no public submit(), which a save calls. Write `public function submit(Post $post, ReleaseData $data)`.',
    ]);
});

it('lists what the sidebar and the user menu cannot show', function () {
    $panel = Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin')
        ->resources([StoryResource::class, UserResource::class])->pages([SettingsPage::class])
        ->navigationItems([
            NavigationItem::make('Nowhere'),
            NavigationItem::make('Script')->url('javascript:alert(1)')->visibleFor('see-scripts'),
            NavigationItem::for(StoryResource::class)->parentItem(StoryResource::class),
            NavigationItem::for(UserResource::class),
            NavigationItem::for(UserResource::class)->url('/users'),
            NavigationItem::for(SettingsPage::class),
            NavigationItem::for(AboutPage::class),
            NavigationItem::for(SiteCluster::class)->group('Site'),
            NavigationItem::make('Drafts')->url('/drafts')->group('Reports')->parentItem(StoryResource::class),
        ])
        ->userMenuItems([MenuItem::make('Nothing'), MenuItem::action(PurgeCache::class)->url('/purge'), MenuItem::make('Script')->url('javascript:alert(1)')]);

    expect(panelProblems($panel))->toBe([
        'navigationItems(): the item [Nowhere] leads nowhere: call url() or urlUsing().',
        'navigationItems(): the item [Script] leads to [javascript:alert(1)]: only a relative URL, or one whose scheme is http, https, mailto or tel, can.',
        'navigationItems(): the item [Script] asks for the ability [see-scripts], which no gate has. Define it with `Gate::define()`.',
        'navigationItems(): the item of UserResource leads to its page: remove its URL.',
        'navigationItems(): two items are of UserResource. Keep one.',
        "navigationItems(): SettingsPage shows in the cluster SiteCluster. Name the cluster's item.",
        'navigationItems(): the panel has no AboutPage. Add it to the panel, or remove the item.',
        "The sidebar: the item [Drafts] is under StoryResource's, which is in another group. Give both one group.",
        'The sidebar: the item of StoryResource is under itself. Choose another parent, or none.',
        "userMenuItems(): the user menu's item [Nothing] leads nowhere: call url() or urlUsing().",
        'userMenuItems(): an item of the user menu runs an action and leads to a URL: keep one of them.',
        'userMenuItems(): the item [Script] leads to [javascript:alert(1)]: only a relative URL, or one whose scheme is http, https, mailto or tel, can.',
    ]);
});

it('refuses to move a navigation that it takes away', function () {
    $panel = Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin')->topNavigation()->withoutNavigation();

    expect(panelProblems($panel))->toBe(['topNavigation() moves the navigation that withoutNavigation() takes away. Keep one of them.'])
        ->and(panelProblems(Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin')->topNavigation()->withoutTopbar()))->toBe(['topNavigation() shows in the bar that withoutTopbar() takes away. Keep one of them.'])
        ->and(panelProblems(Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin')->withoutNavigation()->withoutTopbar()))->toBe(['withoutNavigation() and withoutTopbar() leave the user menu no place. Keep one of them.']);
});

it('lists what keeps the components of the host from loading', function () {
    $panel = Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin')
        ->resources([SketchResource::class])->pages([CalendarPage::class])
        ->assetModules([
            AssetModule::make('build/studio/extensions.js'),
            AssetModule::make('/build/studio/missing.js')->stylesheets(['/build/missing.css']),
            AssetModule::make('/build/faulty/plain.js')->components(['Postcard', 'MapPicker', 'StatusWheel', 'Lamp']),
            AssetModule::make('/build/faulty/lost.js')->components(['Lamp', 'MapThumb', 'Face', 'Bar', 'Calendar']),
        ]);

    expect(panelProblems($panel))->toBe([
        'assetModules(): [build/studio/extensions.js] is no path of the public directory, such as `/build/halogen-extensions/extensions.js`.',
        "assetModules(): [/build/studio/missing.js] isn't in the public directory. Build it first.",
        "assetModules(): [/build/missing.css] isn't in the public directory. Build it first.",
        "assetModules(): [/build/faulty/plain.js] isn't an entry of the manifest.json beside it. Build it again.",
        "assetModules(): [/build/faulty/lost.js] loads [assets/gone-A1.js], which isn't there. Build it again.",
        'assetModules(): [/build/faulty/lost.js] lists [Lamp], which [/build/faulty/plain.js] lists too. Keep one.',
        "SketchResource::form() shows the component [Dial], which no module of assetModules() lists: register it in one, and name it in the module's components().",
        "CalendarPage::component() shows the component [Calendar], which no module of assetModules() lists: register it in one, and name it in the module's pages().",
    ]);
});

it('lists what keeps a dashboard from its place, its filters or its widgets', function () {
    $panel = Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin')->pages([BrokenDashboard::class]);

    expect(panelProblems($panel))->toBe([
        'Faulty\BrokenDashboard::columns() has a grid of 0, 2 columns: give 1 to 255.',
        'Faulty\BrokenDashboard::filtersForm(): [author_id] opens a form or a table of its options, which a page can\'t. Drop createOptionForm(), editOptionForm() and tableSelect().',
        'Faulty\BrokenDashboard::filtersForm(): [limit] runs afterStateUpdated(), and filters are in the page\'s URL alone.',
        'Faulty\BrokenDashboard::filtersForm(): [cover] uploads a file, and filters are in the page\'s URL alone.',
        'Faulty\BrokenDashboard::filtersForm(): Select [author_id]: the panel has no resource of Halogen\Tests\Fixtures\Models\User, whose query and policy say which records it offers. Create one with `php artisan make:halogen-resource Halogen/Tests/Fixtures/Models/User --panel=faulty`.',
        'Faulty\BrokenDashboard::filtersForm(): Faulty\BrokenFilters takes a value that its field has no default for, and the page opens without one. Let it be null, or give it a default.',
        'Faulty\BrokenDashboard::widgets(): PendingComments and PendingComments are both [pending-comments] on one page, which keeps their state by it. Drop one, or give it a `name()` of its own.',
        'Faulty\BrokenDashboard::widgets(): PendingComments asks for the ability [see-comments], which no gate has. Name the model whose policy to ask.',
        'Faulty\BrokenDashboard::widgets(): PendingComments is placed with on(), which is for the pages of a resource.',
        'Faulty\BrokenDashboard::withoutPanelWidgets() leaves out Visitors, which the panel\'s widgets() don\'t add to this page.',
    ]);
});

it('gives a panel one home, outside every cluster', function () {
    $panel = Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin');
    $home = new class extends Dashboard
    {
        public function slug(): string
        {
            return '';
        }

        public function ability(): string
        {
            return 'open-admin';
        }

        public function widgets(): array
        {
            return [];
        }
    };

    expect(fn () => PanelResources::build((clone $panel)->pages([NewsroomDashboard::class, $home::class])->definition(), app()))->toThrow(LogicException::class, 'has the slug [], which')
        ->and(fn () => PanelResources::build((clone $panel)->pages([DeskDashboard::class])->widgets([Visitors::class])->definition(), app()))->toThrow(LogicException::class, 'has widgets() and no home')
        // A plugin can't know whether the application has one.
        ->and(PanelResources::build((clone $panel)->pages([DeskDashboard::class])->plugins([new Redirects(also: fn (Panel $panel) => $panel->widgets([Visitors::class]))])->definition(), app()))->toHaveKey(DeskDashboard::class);
});

it('hides a widget by default only where a user can add it', function () {
    $hides = 'Uptime is hiddenByDefault(), and nobody can add it here.';
    $panel = Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin');
    $reports = fn (Panel $panel): array => array_values(array_filter(panelProblems($panel->pages([ReportsDashboard::class])), fn (string $problem): bool => str_contains($problem, 'hiddenByDefault')));

    expect($reports(clone $panel))->toBe(["ReportsDashboard::widgets(): {$hides} Leave that to a dashboard with layouts, on a panel with `dashboardLayouts()`."])
        ->and($reports((clone $panel)->dashboardLayouts()))->toBe([]);
});

it('lists what keeps an export and an import from their files', function () {
    $panel = Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)->resources([BrokenOrderResource::class]);

    $definition = $panel->definition();
    $resources = PanelResources::build($definition, app());
    config(['filesystems.disks.public' => ['driver' => 'local', 'root' => storage_path('app/public'), 'url' => '/storage', 'visibility' => 'public']]);

    expect(array_map(fn (string $problem): string => str_replace(BrokenOrderResource::class, '', $problem), panelProblems($panel)))->toBe([
        '::export(): two formats are [csv].',
        '::export(): two columns are [reference].',
        '::export(): [packer__password] would tell what '.Editor::class.' hides.',
        '::export(): [title] names a column of '.DepotIssue::class.", but the resource's model is ".Order::class.'.',
        '::import(): [total] is no field that the form writes, which an import writes through.',
        "::import(): [email] has a fallback(), which only a relationship's column takes.",
        "::import(): [packer.name] finds a record by its title, and the form's field offers none. Make it a Select::relationship().",
        '::import(): [issue.title] relates through issue(), and ImportColumn::belongsToMany() takes a BelongsToMany.',
        '::import(): csvEncoding() takes a legacy encoding of the WHATWG Encoding Standard by its name, such as `windows-1250` or `shift_jis`, and not [latin1].',
        '::import(): resolveRecord() finds records by [note], which the import has no column of.',
        '::import(): options() asks for [password], and a queue keeps neither a file nor a password.',
    ])
        ->and(app(TransferProblems::class)->declared($definition, $resources))->toBe(['The queue tells the user under the bell that an import or a queued export ended: add databaseNotifications() to the [faulty] panel.'])
        ->and(app(TransferProblems::class)->declared($panel->databaseNotifications()->definition(), $resources))->toBe([
            "The files of exports and imports are on [public], a public disk, where anyone reads them. Name a private one with `fileDisk()`, or with the panel's `filesDisk()`.",
        ]);
});

it('refuses a download from the user menu', function () {
    $panel = Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin')
        ->userMenuItems([MenuItem::action(PurgeCache::using(fn (Definition $action): Definition => $action->downloads()))]);
    expect(implode(panelProblems($panel)))->toContain("[purge-cache] downloads a file, which an action of a menu can't.");
});

it('lists what queued actions lack around them', function () {
    config(['queue.default' => 'database', 'queue.connections.database.retry_after' => 80]);
    $panel = fn (): Panel => Panel::make('stock')->renderer(PlainRenderer::class)->accessFor('open-admin')->pages([StockDashboard::class]);
    expect(array_values(array_filter(panelProblems($panel()), fn (string $problem): bool => str_contains($problem, '[recount]'))))->toHaveCount(1)
        ->and(implode(panelProblems($panel())))->toContain('[recount] runs on the queue, and tells its user how it ended under the bell: add databaseNotifications() to the panel.')
        ->and(implode(panelProblems($panel()->databaseNotifications())))->not->toContain('recount');
    config(['queue.connections.database.retry_after' => 60]);
    expect(implode(panelProblems($panel()->databaseNotifications())))->toContain("[recount] may run for 60 seconds, and the queue [database] takes its job for lost after 60: raise the connection's `retry_after`.");
});

it('keeps the jobs of an export within what their connection waits', function () {
    config(['queue.default' => 'database', 'queue.connections.database.retry_after' => 90]);
    $panel = fn (): Panel => Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)->resources([BrokenOrderResource::class]);
    expect(Exporter::make()->jobTimeout())->toBe(85)
        ->and(Exporter::make()->timeout(80)->jobTimeout())->toBe(80)
        ->and(panelProblems($panel()->databaseNotifications()))->toContain(BrokenOrderResource::class."::export() may run for 90 seconds, and the queue [database] takes its job for lost after 90: raise the connection's `retry_after`.")
        ->and(implode(panelProblems($panel())))->not->toContain('takes its job for lost');
    config(['queue.connections.database.retry_after' => 3_600]);
    expect(Exporter::make()->jobTimeout())->toBe(300);
});

it('asks for the broadcasts that a list follows', function () {
    $panel = fn (): Panel => Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin')->resources([ParcelResource::class]);
    $asked = ParcelResource::class."::table(): %s follows the panel's broadcasts: add broadcasting() to the [faulty] panel.";

    expect(panelProblems($panel()))->toContain(sprintf($asked, 'autoRefresh()'))->toContain(sprintf($asked, 'liveOnChannel()'))
        ->and(implode(panelProblems($panel()->broadcasting())))->not->toContain("follows the panel's broadcasts");
});

it('refuses a setting of a feature that the panel leaves out', function (Closure $set, array $problems, Closure $add) {
    /** @var Closure(Panel): Panel $set */
    /** @var Closure(Panel): Panel $add */
    /** @var list<string> $problems */
    $of = fn (Panel $panel): array => SettingProblems::of($panel->definition());
    $panel = fn (): Panel => Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin');

    expect($of($set($panel())))->toBe(array_map(fn (string $problem): string => "{$problem} the [faulty] panel.", $problems))
        ->and($of($add($set($panel()))))->toBe([]);
})->with([
    'of the bell' => [
        fn (Panel $panel) => $panel->databaseNotificationsPosition(DatabaseNotificationsPosition::Sidebar)->databaseNotificationsPollingInterval(5),
        ['databaseNotificationsPosition() sets up the bell, and the panel has none: add databaseNotifications() to', 'databaseNotificationsPollingInterval() sets up the bell, and the panel has none: add databaseNotifications() to'],
        fn (Panel $panel) => $panel->databaseNotifications(),
    ],
    'of the drafts' => [fn (Panel $panel) => $panel->collaborationDraftRetention(7), ["collaborationDraftRetention() prunes drafts that the panel doesn't keep: add collaborationDrafts() to"], fn (Panel $panel) => $panel->collaborationDrafts()],
    'of the tokens' => [fn (Panel $panel) => $panel->maxTokenLifetime(7), ['maxTokenLifetime() limits access tokens, and the panel has none: add accessTokens() to'], fn (Panel $panel) => $panel->accessTokens()],
    'of the logo' => [fn (Panel $panel) => $panel->brandLogoHeight('2rem'), ['brandLogoHeight() goes with a logo, and the panel has none: add brandLogo() to'], fn (Panel $panel) => $panel->brandLogo('/logo.svg')],
]);

it('refuses a setting of the global search that the panel leaves out', function () {
    $panel = Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin')->globalSearchDebounce(200);

    expect(SettingProblems::of($panel->definition()))->toBe([])
        ->and(SettingProblems::of($panel->withoutGlobalSearch()->definition()))->toBe(['globalSearchDebounce() sets up the global search, and the panel has none: drop it, or withoutGlobalSearch(), from the [faulty] panel.']);
});

it('leaves a plugin the setting of a feature that the panel leaves out', function () {
    $plugin = new class implements Plugin
    {
        public function id(): string
        {
            return 'look';
        }

        public function schema(): int
        {
            return 1;
        }

        public function register(Panel $panel): void
        {
            $panel->brandLogoHeight('2rem');
        }
    };

    expect(SettingProblems::of(Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin')->plugins([$plugin])->definition()))->toBe([]);
});

it('lists what keeps a list or a widget from following a change', function () {
    $panel = Panel::make('faulty')->renderer(PlainRenderer::class)->accessFor('open-admin');

    expect(panelProblems($panel->pages([RadioDashboard::class])))->toContain('Halogen\Tests\Fixtures\Radio\RadioDashboard::widgets(): ParcelFigures is live() with '.Order::class.', whose records no resource of the panel lists.')
        ->and(panelProblems($panel->resources([ParcelResource::class])))->toContain(ParcelResource::class.'::table(): liveOnChannel(): [parcels.{tenant}] holds `{tenant}`, and the panel has none. Drop it.')
        ->and(panelProblems(Panel::make('campus')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)->resources([CampusCourses::class, CampusLessons::class])->pages([LessonDashboard::class])->databaseNotifications()))
        ->toContain(LessonDashboard::class.'::widgets(): LessonFigures is live() with '.Lesson::class.', whose lists are each under a parent record and told of apart. Leave it out.')
        ->toContain(LessonDashboard::class.'::widgets(): LessonTable shows the table of '.CampusLessons::class.", whose records have their pages under a parent record. Show another resource's.");
});
