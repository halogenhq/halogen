<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags\Tests;

use Closure;
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Eloquent\Columns;
use Halogen\FeatureFlags\CheckFeatureFlags;
use Halogen\FeatureFlags\FeatureFlags;
use Halogen\FeatureFlags\Flag;
use Halogen\FeatureFlags\FlagResource;
use Halogen\FeatureFlags\Flags;
use Halogen\FeatureFlags\Forget;
use Halogen\FeatureFlags\ForgetStored;
use Halogen\FeatureFlags\ForgetValue;
use Halogen\FeatureFlags\StoredValueResource;
use Halogen\FeatureFlags\StoredValues;
use Halogen\FeatureFlags\TurnOff;
use Halogen\FeatureFlags\TurnOffFor;
use Halogen\FeatureFlags\TurnOffStored;
use Halogen\FeatureFlags\TurnOn;
use Halogen\FeatureFlags\TurnOnApplication;
use Halogen\FeatureFlags\TurnOnFor;
use Halogen\FeatureFlags\TurnOnStored;
use Halogen\FeatureFlags\TurnValueOff;
use Halogen\FeatureFlags\TurnValueOn;
use Halogen\FeatureFlags\ValuesOfFlag;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Testing\ResourceTester;
use Halogen\Testing\StoreFixtures;
use Illuminate\Database\Events\QueryExecuted;
use Illuminate\Foundation\Application;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\DB;
use Laravel\Pennant\Feature;
use Laravel\Pennant\FeatureManager;
use LogicException;
use Orchestra\Testbench\Attributes\DefineEnvironment;

final class FeatureFlagsTest extends TestCase
{
    private Member $ada;

    private Member $linus;

    protected function setUp(): void
    {
        parent::setUp();
        AdminPanelProvider::$checks = 0;
        $this->actingAs(Member::staff());
        [$this->ada, $this->linus] = [Member::named('Ada Lovelace'), Member::named('Linus Reader')];
    }

    public function test_the_plugin_conforms(): void
    {
        $this->assertPluginConforms('feature-flags');
        $this->assertPanelBoots();
        $this->assertPanelBoots('desk');
    }

    public function test_the_stores_conform(): void
    {
        foreach (['north' => 1, 'east' => 1, 'south' => 2] as $region => $hour) {
            $this->travelTo("2026-12-27 0{$hour}:00:00");
            Feature::for($region)->activate('beta');
        }

        $this->assertStoreConforms(app(Flags::class), new StoreFixtures(array_values(array_map(Flag::idOf(...), Feature::defined())), ['LAY', ['layout']]));
        $this->assertStoreConforms(app(StoredValues::class), new StoreFixtures($this->ids(), ['nort', [$this->ids()[0]]], 'updated_at'));
    }

    public function test_the_list_tells_whom_each_flag_is_on_for_and_checks_none(): void
    {
        Feature::for($this->ada)->activate('new-editor');
        Feature::for($this->linus)->deactivate('new-editor');
        Feature::for($this->ada)->value('layout');
        Feature::globally()->activate('read-only');

        $page = $this->flags()->index()->assertCountTableRecords(6)
            ->assertTableColumnState('state', 'mixed', 'new-editor')->assertTableColumnState('on', 1, 'new-editor')->assertTableColumnState('off', 1, 'new-editor')
            ->assertTableColumnState('scopes', ['Member'], 'new-editor')
            ->assertTableColumnState('state', 'other', 'layout')
            ->assertTableColumnState('state', 'on', 'read-only')->assertTableColumnState('scopes', ['The whole application'], 'read-only')
            ->assertTableColumnState('state', 'unchecked', 'beta')->assertTableColumnState('scopes', ['Member', 'The whole application'], 'beta')
            ->assertTableColumnState('scopes', [], 'team~2Fbilling');
        $this->flags()->show('new-editor');

        $this->assertContains(NewCheckout::class, Arr::pluck((array) $page->prop('records.data'), 'name'));
        $this->assertSame(0, AdminPanelProvider::$checks);
        $this->assertDatabaseCount('features', 4);
    }

    public function test_the_page_of_a_flag_lists_its_values_newest_first(): void
    {
        $hidden = Member::named('Secret Agent', 'private.example');
        foreach ([$this->ada, $this->linus, $hidden] as $minute => $member) {
            $this->travelTo("2026-12-27 08:0{$minute}:00");
            Feature::for($member)->activate('beta');
        }
        Feature::for(null)->activate('beta');
        Feature::globally()->activate('beta');
        Feature::for($this->ada)->activate('new-editor');

        $rows = $this->values('beta');

        $this->assertEqualsCanonicalizing(['The whole application', 'Guests', Member::class."|{$hidden->id}", 'Linus Reader', 'Ada Lovelace'], array_column($rows, 'holder'));
        $this->assertSame(['Linus Reader', 'Ada Lovelace'], array_slice(array_column($rows, 'holder'), -2));
        $page = $this->storedValues()->index();
        $page->assertRecordActionVisible(TurnValueOff::class, $this->idOf('beta', $this->ada))->assertRecordActionHidden(TurnValueOn::class, $this->idOf('beta', $this->ada))
            ->assertRecordActionHidden(TurnValueOff::class, $this->idOf('beta', $hidden))->assertRecordActionHidden(ForgetValue::class, $this->idOf('beta', $hidden));
        $this->panel()->list('feature-flag-values?search=ada@reader')->assertCountTableRecords(2);
        $this->panel()->list('feature-flag-values?search=secret@private')->assertCountTableRecords(0);
        $this->panel()->list('feature-flag-values?filter[flag]=beta&filter[state]=off')->assertCountTableRecords(0);
    }

    public function test_a_flag_is_turned_on_and_off_for_the_one_picked(): void
    {
        $picked = $this->picked('linus@');

        $this->flags()->callAction(TurnOnFor::class, 'beta', ['holder' => $picked])->assertRedirect();
        $this->assertTrue(Feature::for($this->linus)->active('beta'));
        $this->flags()->callAction(TurnOffFor::class, 'beta', ['holder' => $picked])->assertRedirect();
        Feature::flushCache();
        $this->assertFalse(Feature::for($this->linus)->active('beta'));

        $this->assertFalse(Feature::for($this->ada)->active('beta'));
        $entry = ActivityLogEntry::query()->where('event', 'turn-off-for')->sole();
        $this->assertSame(['feature-flags', 'beta'], [$entry->resource, $entry->record_key]);
        // MySQL reorders the keys of an object in a JSON column, which `assertEquals` leaves out of account.
        $this->assertEquals([['field' => 'value', 'label' => 'Linus Reader', 'old' => 'On', 'new' => 'Off']], $entry->changes);
    }

    public function test_the_picker_offers_only_whom_the_user_may_view(): void
    {
        $hidden = Member::named('Secret Agent', 'private.example');

        $this->assertSame([], $this->offered('secret@'));
        foreach (["0|{$hidden->id}", '0|abc', '7|1', 'nobody', '0|999999'] as $forged) {
            $this->flags()->callAction(TurnOnFor::class, 'beta', ['holder' => $forged])->assertInvalid(['holder']);
        }
        $this->assertDatabaseCount('features', 0);
    }

    public function test_all_stored_values_change_and_whoever_has_none_keeps_the_rule(): void
    {
        Feature::for($this->ada)->deactivate('new-editor');
        Feature::for($this->ada)->activate('beta');

        $this->flags()->callAction(TurnOnStored::class, 'new-editor')->assertRedirect();
        $this->assertSame(['On'], $this->statesOf('new-editor'));
        $this->flags()->callAction(TurnOffStored::class, 'new-editor')->assertRedirect();
        $this->assertSame(['Off'], $this->statesOf('new-editor'));
        Feature::flushCache();
        $this->assertTrue(Feature::for($this->linus)->active('new-editor'));
        $this->flags()->callAction(ForgetStored::class, 'new-editor')->assertRedirect();

        $this->assertSame([], $this->statesOf('new-editor'));
        $this->assertSame(['On'], $this->statesOf('beta'));
        $this->assertContainsEquals(['field' => 'off', 'label' => 'Off', 'old' => 1, 'new' => 0], ActivityLogEntry::query()->where('event', 'forget-stored')->sole()->changes);
        $this->assertContainsEquals(['field' => 'on', 'label' => 'On', 'old' => 1, 'new' => 0], ActivityLogEntry::query()->where('event', 'turn-off-stored')->sole()->changes);
    }

    public function test_a_flag_of_the_whole_application_needs_no_picker(): void
    {
        $this->flags()->show('read-only')->assertHeaderActionVisible(TurnOn::class)->assertHeaderActionHidden(TurnOnFor::class)->assertHeaderActionHidden(Forget::class);

        $this->flags()->callAction(TurnOn::class, 'read-only')->assertRedirect();
        $this->assertTrue(Feature::globally()->active('read-only'));
        $this->flags()->callAction(TurnOff::class, 'read-only')->assertRedirect();
        Feature::flushCache();
        $this->assertFalse(Feature::globally()->active('read-only'));
        $this->flags()->callAction(Forget::class, 'read-only')->assertRedirect();
        $this->assertDatabaseCount('features', 0);
    }

    public function test_a_flag_that_takes_anyone_is_turned_on_for_the_whole_application_too(): void
    {
        Feature::for($this->ada)->deactivate('beta');
        $this->flags()->show('beta')->assertHeaderActionVisible(TurnOnFor::class)->assertHeaderActionVisible(TurnOnApplication::class)->assertHeaderActionHidden(TurnOn::class);

        $this->flags()->callAction(TurnOnApplication::class, 'beta')->assertRedirect();

        $this->assertTrue(Feature::globally()->active('beta'));
        $this->assertFalse(Feature::for($this->ada)->active('beta'));
    }

    public function test_a_stored_value_is_changed_and_forgotten_from_its_row(): void
    {
        Feature::for($this->ada)->activate('beta');
        Feature::for($this->linus)->activate('beta');
        $id = $this->idOf('beta', $this->ada);

        $this->storedValues()->callAction(TurnValueOff::class, $id)->assertRedirect();
        Feature::flushCache();
        $this->assertFalse(Feature::for($this->ada)->active('beta'));
        $this->storedValues()->callAction(ForgetValue::class, $id)->assertRedirect();

        $this->assertDatabaseCount('features', 1);
        $this->storedValues()->callAction(ForgetValue::class, $id)->assertNotFound();
        $entry = ActivityLogEntry::query()->where('event', 'forget-value')->sole();
        $this->assertSame('Ada Lovelace', $entry->record_title);
        $this->assertStringContainsString('beta', (string) json_encode($entry->changes));
    }

    public function test_what_the_panel_cannot_change_is_shown_alone(): void
    {
        Feature::for($this->ada)->value('layout');
        Feature::for($this->linus)->activate('layout');

        $this->assertStringContainsString('{"label":"Other","value":"other"}', (string) json_encode($this->flags()->index()->props));
        $this->flags()->index()->assertTableColumnState('state', 'other', 'layout')->assertTableColumnState('on', null, 'layout');
        foreach (['layout' => 'aren\'t on or off', 'team~2Fbilling' => 'told whom it'] as $flag => $notice) {
            $page = $this->flags()->show($flag);
            $this->assertStringContainsString($notice, (string) json_encode($page->props, JSON_UNESCAPED_SLASHES));
            foreach ([TurnOnFor::class, TurnOnStored::class, ForgetStored::class, TurnOn::class, TurnOnApplication::class] as $action) {
                $page->assertHeaderActionHidden($action);
            }
        }
        $this->assertSame(['"compact"'], array_values(array_filter(array_map(fn (array $row): mixed => Arr::get($row, '$cells.state.description'), $this->values('layout')))));
        $this->flags()->callAction(ForgetStored::class, 'layout')->assertForbidden();
        $this->storedValues()->callAction(ForgetValue::class, $this->idOf('layout', $this->linus))->assertForbidden();
        $this->assertDatabaseCount('features', 2);
    }

    public function test_the_values_are_counted_and_read_in_a_query_each(): void
    {
        foreach (['north' => true, 'east' => true, 'south' => false] as $region => $state) {
            Feature::for($region)->activate('beta', $state);
        }
        $read = [];
        DB::listen(function (QueryExecuted $query) use (&$read): void {
            if (preg_match('/from ["`]features["`]/', $query->sql) === 1) {
                $read[] = $query->sql;
            }
        });

        foreach (['' => 3, '&filter[state]=on' => 2, '&filter[state]=off' => 1, '&filter[state]=other' => 0] as $filter => $total) {
            $this->panel()->list("feature-flag-values?filter[flag]=beta{$filter}")->assertCountTableRecords($total);
        }

        $this->assertCount(8, $read);
    }

    public function test_a_panel_with_tenants_names_only_the_tenants_own_and_changes_every_tenants_values(): void
    {
        [$north, $south] = [Team::query()->create(['name' => 'North']), Team::query()->create(['name' => 'South'])];
        [$here, $elsewhere] = [Member::named('Mira North', team: $north), Member::named('Jonas South', team: $south)];
        Feature::for($here)->activate('beta');
        Feature::for($elsewhere)->activate('beta');
        $desk = $this->panel('desk', $north);

        $rows = $desk->widgetData(ValuesOfFlag::class, 'feature-flags/beta')['records']['data'];
        $this->assertEqualsCanonicalizing(['Mira North', Member::class."|{$elsewhere->id}"], array_column($rows, 'holder'));
        $flags = $desk->resource(FlagResource::class);
        $flags->callAction(TurnOffFor::class, 'beta', ['holder' => "0|{$elsewhere->id}"])->assertInvalid(['holder']);
        $flags->callAction(TurnOffStored::class, 'beta')->assertRedirect();

        $this->assertSame(['Off'], $this->statesOf('beta'));
    }

    public function test_a_panel_without_a_resource_of_the_scope_refuses_to_boot(): void
    {
        $this->expectException(LogicException::class);
        $this->expectExceptionMessage('names '.Team::class.', which no resource of the panel lists.');

        $this->boot(fn (): FeatureFlags => FeatureFlags::make()->featureScope((new Columns(Team::class))->name));
    }

    public function test_what_the_plugin_directory_checks_boots_and_opens(): void
    {
        $this->boot(CheckFeatureFlags::make(...));

        $this->assertPanelBoots('print');
        $this->actingAs(Member::named('Board Reader', 'board.example'));
        $this->panel('print')->resource(FlagResource::class)->index()->assertCountTableRecords(6)->assertTableColumnState('scopes', ['The whole application'], 'beta');
        $this->panel('print')->resource(FlagResource::class)->show('read-only')->assertHeaderActionVisible(TurnOn::class);
    }

    #[DefineEnvironment('keepsValuesElsewhere')]
    public function test_a_store_that_lists_no_values_still_turns_a_flag_on(): void
    {
        $this->flags()->index()->assertTableColumnState('state', 'unknown', 'beta')->assertTableColumnState('on', null, 'beta');
        $this->assertSame([], $this->values('beta'));
        $this->flags()->callAction(TurnOnFor::class, 'beta', ['holder' => $this->picked('ada@')])->assertRedirect();
        $this->assertSame(['beta', true], [RemoteStore::$last['feature'], RemoteStore::$last['value']]);
        $this->flags()->callAction(TurnOffStored::class, 'beta')->assertRedirect();
        $this->assertSame(['beta', false], [RemoteStore::$last['feature'], RemoteStore::$last['value']]);
    }

    #[DefineEnvironment('keepsValuesInMemory')]
    public function test_values_in_memory_are_not_changed(): void
    {
        $page = $this->flags()->show('beta')->assertHeaderActionHidden(TurnOnFor::class)->assertHeaderActionHidden(TurnOn::class);

        $this->assertStringContainsString('are in memory', (string) json_encode($page->props));
        $this->flags()->callAction(TurnOn::class, 'beta')->assertForbidden();
    }

    public function test_a_missing_table_is_told_of(): void
    {
        config(['pennant.stores.database.table' => 'flags']);

        $page = $this->flags()->index()->assertCountTableRecords(6);

        $this->assertStringContainsString('no [flags] table', (string) json_encode($page->props));
        $this->assertSame([], $this->values('beta'));
    }

    public function test_seeing_the_flags_and_changing_them_are_asked_apart(): void
    {
        Feature::for($this->ada)->activate('beta');
        $id = $this->idOf('beta', $this->ada);
        $this->flags()->show('beta')->assertHeaderActionVisible(TurnOffStored::class)->assertHeaderActionHidden(TurnOnStored::class);

        $this->actingAs(Member::named('Board Member', 'board.example'));
        $this->flags()->show('beta')->assertHeaderActionHidden(TurnOnFor::class)->assertHeaderActionHidden(TurnOffStored::class);
        $this->storedValues()->index()->assertRecordActionHidden(ForgetValue::class, $id);
        $this->flags()->callAction(TurnOffStored::class, 'beta')->assertForbidden();
        $this->storedValues()->callAction(ForgetValue::class, $id)->assertForbidden();

        $this->actingAs($this->linus);
        foreach (['feature-flags', 'feature-flags/beta', 'feature-flag-values'] as $path) {
            $this->get("/admin/{$path}")->assertForbidden();
        }
        $this->flags()->callAction(TurnOffStored::class, 'beta')->assertForbidden();
        $this->assertSame(['On'], $this->statesOf('beta'));
    }

    public function test_the_plugin_speaks_vietnamese(): void
    {
        $words = json_decode((string) file_get_contents(__DIR__.'/../lang/vi.json'), true);
        $this->assertIsArray($words);
        $said = [];
        foreach (glob(__DIR__.'/../src/*.php') ?: [] as $file) {
            preg_match_all('/(?:__|trans\(\)->string)\(\'((?:[^\'\\\\]|\\\\.)*)\'/', (string) file_get_contents($file), $found);
            $said = [...$said, ...array_map(stripslashes(...), $found[1])];
        }

        $this->assertEqualsCanonicalizing(array_values(array_unique($said)), array_keys($words));
    }

    protected function keepsValuesElsewhere(Application $app): void
    {
        $app->make('config')->set(['pennant.stores.remote' => ['driver' => 'remote'], 'pennant.default' => 'remote']);
        $app->afterResolving(FeatureManager::class, fn (FeatureManager $features) => $features->extend('remote', fn (): RemoteStore => new RemoteStore));
    }

    protected function keepsValuesInMemory(Application $app): void
    {
        $app->make('config')->set('pennant.default', 'array');
    }

    /** @param Closure(): FeatureFlags $plugin */
    private function boot(Closure $plugin): void
    {
        app()->register(new class(app(), $plugin) extends PanelProvider
        {
            /** @param Closure(): FeatureFlags $plugin */
            public function __construct(Application $app, private readonly Closure $plugin)
            {
                parent::__construct($app);
            }

            public function panel(): Panel
            {
                return Panel::make('print')->renderer(React::class)->accessFor('open-admin')->plugins([($this->plugin)()]);
            }
        });
    }

    private function flags(): ResourceTester
    {
        return $this->panel()->resource(FlagResource::class);
    }

    private function storedValues(): ResourceTester
    {
        return $this->panel()->resource(StoredValueResource::class);
    }

    /** @return list<array<string, mixed>> The rows of the flag's page. */
    private function values(string $flag): array
    {
        /** @var list<array<string, mixed>> */
        return Arr::get($this->panel()->widgetData(ValuesOfFlag::class, "feature-flags/{$flag}"), 'records.data');
    }

    /** @return list<string> */
    private function statesOf(string $flag): array
    {
        return array_values(DB::table('features')->where('name', $flag)->distinct()->pluck('value')->map(fn (string $value): string => $value === 'true' ? 'On' : 'Off')->all());
    }

    /** @return list<string> */
    private function ids(): array
    {
        return array_values(DB::table('features')->orderBy('id')->pluck('id')->map(strval(...))->all());
    }

    private function idOf(string $flag, Member $member): string
    {
        $id = DB::table('features')->where('name', $flag)->where('scope', Feature::serializeScope($member))->value('id');
        $this->assertIsNumeric($id);

        return (string) $id;
    }

    /** @return array<string, string> What the picker finds, by its value. */
    private function offered(string $search): array
    {
        /** @var array<string, string> */
        return array_column((array) $this->getJson("/admin/feature-flags/beta/actions/turn-on-for/fields/holder/options?search={$search}")->assertOk()->json(), 'label', 'value');
    }

    private function picked(string $search): string
    {
        $options = $this->offered($search);
        $this->assertCount(1, $options);

        return (string) array_key_first($options);
    }
}
