<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Entries\TextEntry;
use Halogen\Events\PageActionRan;
use Halogen\Events\PageSaved;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Schema\Operation;
use Halogen\Testing\HalogenPage;
use Halogen\Tests\Fixtures\Lounge\DoorPage;
use Halogen\Tests\Fixtures\Models\Status;
use Halogen\Tests\Fixtures\Studio\CalendarPage;
use Halogen\Tests\Fixtures\Studio\PurgeCache;
use Halogen\Tests\Fixtures\Studio\SettingsData;
use Halogen\Tests\Fixtures\Studio\SettingsPage;
use Halogen\Tests\Fixtures\Studio\SiteCluster;
use Halogen\Tests\StudioTestCase;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Session;
use Inertia\Testing\AssertableInertia;
use PHPUnit\Framework\ExpectationFailedException;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patch;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(StudioTestCase::class);

it('shows widgets around the form to those who may see them', function () {
    actingAs(user('admin'));
    $page = get('/studio/about')->assertOk();
    propsOf($page, 'PagesShowProps');
    expect(array_column((array) $page->inertiaProps('headerWidgets'), 'name'))->toBe(['release-figures'])
        ->and(array_column((array) $page->inertiaProps('footerWidgets'), 'name'))->toBe(['team'])
        ->and($page->inertiaProps('widget:release-figures'))->toHaveKey('stats.0.value', 1);

    Session::flush();
    actingAs(user('freelancer', 'freelancer@example.com'));
    $page = get('/studio/about')->assertOk();
    expect($page->inertiaProps('headerWidgets'))->toBe([])->and($page->inertiaProps('footerWidgets'))->toBe([])
        ->and((array) $page->inertiaProps())->not->toHaveKey('widget:release-figures');
});

/**
 * Binds a page of the settings that offers a tagline by the field of each operation, which names it.
 *
 * @param  Closure(Closure(string): Select): list<Select|TextInput|TextEntry>  $taglines
 */
function settingsOf(?SettingsData $mounted, Closure $taglines): void
{
    app()->bind(SettingsPage::class, fn () => new /** @extends FormPage<SettingsData> */ class($mounted, $taglines) extends FormPage
    {
        protected string $data = SettingsData::class;

        /** @param Closure(Closure(string): Select): list<Select|TextInput|TextEntry> $taglines */
        public function __construct(private readonly ?SettingsData $mounted, private readonly Closure $taglines) {}

        public function ability(): string
        {
            return 'open-settings';
        }

        public function submitAbility(): string
        {
            return 'change-settings';
        }

        public function slug(): string
        {
            return 'settings';
        }

        public function cluster(): string
        {
            return SiteCluster::class;
        }

        public function form(Columns $settings): Form
        {
            return Form::make([
                TextInput::make($settings->name)->required(),
                ...($this->taglines)(fn (string $label): Select => Select::make($settings->tagline)->searchResultsUsing(fn (string $search): array => ['iron' => $label])->optionLabelsUsing(fn (array $taglines): array => ['iron' => $label])),
            ]);
        }

        public function mount(): ?SettingsData
        {
            return $this->mounted;
        }

        public function submit(SettingsData $data): void {}
    });
}

it('searches the field that a page shows, of two on one column, by whether it mounts something', function (?SettingsData $mounted, string $label) {
    settingsOf($mounted, fn (Closure $tagline): array => [$tagline('Iron, at first')->hiddenOn(Operation::Edit), $tagline('Iron, since')->hiddenOn(Operation::Create)]);
    actingAs(user('admin'));

    getJson('/studio/site/settings/fields/tagline/options')->assertOk()->assertExactJson([['label' => $label, 'value' => 'iron']]);
})->with([
    'nothing' => [null, 'Iron, at first'],
    'its data' => [new SettingsData('The Forge', 'iron'), 'Iron, since'],
]);

it('renders an entry with Markdown beside the field that holds its text', function () {
    $tagline = (new Columns(SettingsData::class))->tagline;
    settingsOf(new SettingsData('The Forge', 'Written *well*'), fn (): array => [TextInput::make($tagline), TextEntry::make($tagline)->markdown()]);

    actingAs(user('admin'));
    expect(get('/studio/site/settings')->assertOk()->inertiaProps('record'))->toMatchArray(['tagline' => 'Written *well*', '$html' => ['tagline' => 'Written <em>well</em>']]);

    Session::flush();
    actingAs(user('editor', 'editor@example.com'));
    $read = (array) get('/studio/site/settings')->assertOk()->inertiaProps('record');
    expect($read)->toMatchArray(['tagline' => 'Written <em>well</em>'])->and($read)->not->toHaveKey('$html');
});

it('labels what a page holds by the field that it shows, of two on one column, by whether the user may save it', function (string $role, string $label) {
    settingsOf(new SettingsData('The Forge', 'iron'), fn (Closure $tagline): array => [$tagline('Iron, to change')->hiddenOn(Operation::View), $tagline('Iron, to read')->visibleOn(Operation::View)]);
    actingAs(user($role));

    expect(get('/studio/site/settings')->assertOk()->inertiaProps('optionLabels'))->toBe(['tagline' => $label]);
})->with(['who may' => ['admin', 'Iron, to change'], 'who may not' => ['editor', 'Iron, to read']]);

it('shows what a page mounts to those who may read it, and why they can\'t save it', function () {
    actingAs(user('admin'));
    $page = get('/studio/site/settings')->assertOk();
    propsOf($page, 'PagesShowProps');
    HalogenPage::from($page)->assertFormFieldVisible('name')->assertFormFieldDoesNotExist('unknown');
    expect($page->inertiaProps('page'))->toMatchArray(['slug' => 'site/settings', 'title' => 'Settings', 'submit' => true])
        ->and($page->inertiaProps('page.headerActions.0.name'))->toBe('purge-cache')
        ->and($page->inertiaProps('record'))->toBe([
            'length' => '9 letters', 'name' => 'The Forge', 'tagline' => 'Written well', 'opens_on' => null, 'status' => 'draft', 'is_open' => true, '$version' => etag('site/settings', app(SettingsPage::class)->version()),
        ])
        ->and($page->inertiaProps('formActions'))->toBe(['shout' => []])
        ->and($page->inertiaProps('breadcrumbs'))->toBe([['title' => 'Site', 'url' => '/studio/site'], ['title' => 'Settings']])
        ->and($page->inertiaProps('subNavigation.0.isActive'))->toBeTrue();

    Session::flush();
    actingAs(user('editor', 'editor@example.com'));
    $read = get('/studio/site/settings')->assertOk();
    propsOf($read, 'PagesShowProps');
    expect($read->inertiaProps('page.submitDenial'))->toBe('Only admins change the settings.')
        ->and((array) $read->inertiaProps('page'))->not->toHaveKey('submit')
        ->and((array) $read->inertiaProps('record'))->not->toHaveKeys(['$version', 'fee', 'api_key'])
        ->and($read->inertiaProps('formActions'))->toBe([]);
    patchJson('/studio/site/settings', ['name' => 'Mine'])->assertForbidden();
    postJson('/studio/site/settings/form-state', ['field' => 'name', 'state' => ['name' => 'x']])->assertForbidden();
    postJson('/studio/site/settings/form-actions/shout', ['state' => []])->assertForbidden();

    Session::flush();
    actingAs(user('writer', 'writer@example.com'));
    get('/studio/site/settings')->assertForbidden();
});

it('reads the actions of a page through the test kit', function () {
    /** @var StudioTestCase $this */
    actingAs(user('admin'));
    foreach (['site/settings', 'calendar'] as $path) {
        $this->panel('studio')->get($path)->assertPageActionVisible(PurgeCache::class)->assertPageActionEnabled(PurgeCache::class)->assertPageActionHidden('shout');
    }
    expect(fn () => $this->panel('studio')->get('calendar')->assertPageActionHidden('purge-cash'))->toThrow(ExpectationFailedException::class, 'The panel declares no action purge-cash: it has cache-report,');
    expect(fn () => $this->panel('studio')->get('site/settings')->assertHeaderActionHidden(PurgeCache::class))->toThrow(ExpectationFailedException::class, 'use assertPageActionVisible()');

    Session::flush();
    actingAs(user('editor', 'editor@example.com'));
    $page = $this->panel('studio')->get('site/settings')->assertPageActionDisabled(PurgeCache::class, 'Only admins change the settings.');
    expect(fn () => $page->assertPageActionEnabled(PurgeCache::class))->toThrow(ExpectationFailedException::class, 'should enable the page action [purge-cache]');
});

it('runs the actions of a page through the test kit', function () {
    /** @var StudioTestCase $this */
    actingAs(user('admin'));
    $studio = $this->panel('studio');
    $studio->callPageFormAction(SettingsPage::class, 'shout', ['name' => 'Anvil'])->assertOk()->assertJsonPath('state.name', 'ANVIL');
    $ran = $studio->callPageAction(SettingsPage::class, PurgeCache::class, ['store' => 'images'])->assertSaved()
        ->assertNotification(Notification::make('Purged images'));
    expect(fn () => $ran->assertNotification(Notification::make('Purged images')->body('All of them.')))->toThrow(ExpectationFailedException::class, 'All of them.')
        ->and(fn () => $studio->callPageAction(DoorPage::class, PurgeCache::class))->toThrow(LogicException::class, 'has no page');
});

it('saves what the user changed of a page, and keeps the rest', function () {
    Event::fake([PageSaved::class]);
    actingAs(user('admin'));
    from('/studio/site/settings')->patch('/studio/site/settings', ['name' => '  Anvil ', 'is_open' => false, 'tagline' => 'Ignored', 'opens_on' => '2027-01-02', 'status' => 'published', 'fee' => 9], ['If-Match' => etag('site/settings', app(SettingsPage::class)->version())])
        ->assertRedirect('/studio/site/settings')->assertInertiaFlash('toasts.0.title', 'Saved');

    /** @var SettingsData $saved */
    $saved = Cache::get('settings');
    expect([$saved->name, $saved->is_open, $saved->tagline, $saved->opens_on?->toDateString(), $saved->status, $saved->fee])
        ->toBe(['Anvil', false, 'Written well', '2027-01-02', Status::Published, 5]);
    Event::assertDispatched(fn (PageSaved $event): bool => $event->changed === ['name', 'opens_on', 'status', 'is_open'] && $event->page === SettingsPage::class);
});

it('refuses what a page\'s form doesn\'t take', function () {
    actingAs(user('admin'));
    patchJson('/studio/site/settings', ['name' => str_repeat('a', 21), 'status' => 'lost'])->assertUnprocessable()->assertJsonValidationErrors(['name', 'status']);
    patchJson('/studio/site/settings', ['name' => ''], ['Precognition' => 'true', 'Precognition-Validate-Only' => 'name'])->assertUnprocessable()->assertJsonValidationErrors(['name']);
    patchJson('/studio/site/settings', ['name' => 'Anvil'], ['Precognition' => 'true', 'Precognition-Validate-Only' => 'name'])->assertNoContent();
    expect(Cache::get('settings'))->toBeNull();
});

it('writes nothing over another save, and tells what that one wrote', function () {
    actingAs(user('admin'));
    $version = etag('site/settings', app(SettingsPage::class)->version());
    Cache::forever('settings', new SettingsData('Theirs'));
    from('/studio/site/settings')->patch('/studio/site/settings', ['name' => 'Mine'], ['If-Match' => $version])
        ->assertRedirect('/studio/site/settings')
        ->assertInertiaFlash('conflict.theirs.name', 'Theirs')
        ->assertInertiaFlash('conflict.version', etag('site/settings', app(SettingsPage::class)->version()))
        ->assertInertiaFlashMissing('toasts');
    expect(app(SettingsPage::class)->mount()->name)->toBe('Theirs');
});

it('runs the live fields and the actions of a page\'s form', function () {
    Event::fake([PageActionRan::class]);
    actingAs(user('admin'));
    postJson('/studio/site/settings/form-state', ['field' => 'name', 'state' => ['name' => 'Anvil', 'is_open' => true]])->assertOk()->assertJsonPath('state.tagline', 'About Anvil');
    postJson('/studio/site/settings/form-actions/shout', ['state' => ['name' => 'Anvil']])->assertOk()->assertJsonPath('state.name', 'ANVIL');
    from('/studio/site/settings')->post('/studio/site/settings/actions/purge-cache', ['store' => 'images'])->assertRedirect('/studio/site/settings')->assertInertiaFlash('toasts.0.title', 'Purged images');
    Event::assertDispatched(fn (PageActionRan $event): bool => $event->action === 'shout' && $event->page === SettingsPage::class);
    Event::assertDispatched(fn (PageActionRan $event): bool => $event->action === 'purge-cache');
});

it('shows a page without a submit read-only, from its defaults', function () {
    actingAs(user('writer'));
    $page = get('/studio/about')->assertOk();
    propsOf($page, 'PagesShowProps');
    expect((array) $page->inertiaProps('page'))->toHaveKey('subheading', 'What runs here');
    expect((array) $page->inertiaProps('page'))->not->toHaveKeys(['submit', 'submitDenial']);
    expect((array) $page->inertiaProps())->not->toHaveKeys(['record', 'breadcrumbs']);
    patch('/studio/about', ['release' => '3'])->assertMethodNotAllowed();
});

it('shows a page of the host\'s, whose handlers its ability keeps too', function () {
    actingAs(user('admin'));
    $page = get('/studio/calendar?month=2027-01')->assertOk();
    propsOf($page, 'HostPageProps');
    $page->assertInertia(fn (AssertableInertia $page): AssertableInertia => $page->component('Calendar')->where('title', 'Calendar')->where('props.month', '2027-01')->where('maxContentWidth', 'full')->has('headerActions', 3)->etc());
    postJson('/studio/calendar/move-event', ['day' => '2027-01-03'])->assertOk()->assertExactJson(['moved' => '2027-01-03']);
    postJson('/studio/calendar/move-event', [])->assertUnprocessable();
    expect(CalendarPage::url(['month' => '2027-02']))->toBe('http://localhost/studio/calendar?month=2027-02')
        ->and(CalendarPage::handlerUrl('move-event'))->toBe('http://localhost/studio/calendar/move-event');

    Session::flush();
    actingAs(user('writer', 'writer@example.com'));
    get('/studio/calendar')->assertForbidden();
    postJson('/studio/calendar/move-event', ['day' => '2027-01-03'])->assertForbidden();
});

it('links from the header of a page to those who may follow', function () {
    actingAs(user('admin'));
    $props = wire(propsOf(get('/studio/calendar'), 'HostPageProps'));
    expect(data_get($props, 'headerActions.2'))->toMatchArray(['name' => 'help', 'label' => 'Help', 'openUrlInNewTab' => true])
        ->and(data_get($props, 'actionStates.help'))->toBe(['url' => 'https://example.com/help']);
    from('/studio/calendar')->post('/studio/calendar/actions/help')->assertNotFound();

    Session::flush();
    actingAs(user('editor', 'editor@example.com'));
    expect(data_get(wire(propsOf(get('/studio/calendar'), 'HostPageProps')), 'headerActions.*.name'))->not->toContain('help');
});

it("answers a page action's download at its link, or goes back with the toast", function () {
    actingAs(user('admin'));
    $link = (string) from('/studio/calendar')->post('/studio/calendar/actions/cache-report', ['store' => 'pages'], ['X-Inertia' => 'true'])->assertStatus(409)->headers->get('X-Inertia-Location');
    from('/studio/calendar')->get($link)->assertRedirect('/studio/calendar')->assertInertiaFlash('toasts.0.title', 'Purged pages');
    get($link)->assertNotFound();
});
