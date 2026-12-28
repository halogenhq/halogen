<?php

declare(strict_types=1);

namespace Halogen\Settings\Tests;

use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Schema\AiScope;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Log;
use Illuminate\Testing\TestResponse;
use LogicException;
use RuntimeException;
use Spatie\LaravelSettings\Events\SavingSettings;
use Spatie\LaravelSettings\Events\SettingsSaved;
use Symfony\Component\HttpFoundation\Response;

final class SettingsTest extends TestCase
{
    // Short, since the text of a trace cuts a longer argument.
    private const string OLD = 'sk_live_old_4821';

    private const string NEW = 'sk_live_new_7315';

    public function test_the_panels_boot(): void
    {
        $this->assertPanelBoots();
        $this->assertPanelBoots('stores');
    }

    public function test_the_page_shows_the_settings_and_never_a_secret(): void
    {
        $this->actingAs(Member::named('Manager'));

        $page = $this->panel()->get('payments')
            ->assertProp('page.submit', true)
            ->assertProp('record.provider', 'stripe')
            ->assertProp('record.mode', 'test')
            ->assertProp('record.note', 'Paid by card')
            ->assertMissingProp('record.api_key')
            ->assertMissingProp('record.webhook_secret');
        $this->assertStringNotContainsString(self::OLD, (string) json_encode($page->prop('record')));
        $this->get('/admin/payments')->assertOk()->assertDontSee(self::OLD);
    }

    public function test_a_save_reaches_the_applications_code(): void
    {
        $this->actingAs(Member::named('Manager'));
        $this->assertSame('stripe', $this->settings()->provider);

        $this->save(['provider' => 'adyen', 'mode' => 'live', 'api_key' => self::NEW, 'note' => null, 'starts_at' => '2027-01-02T09:30:00Z'])->assertInertiaFlash('toasts.0.status', 'success');

        $settings = $this->settings();
        $this->assertSame(['adyen', Mode::Live, self::NEW, null, []], [$settings->provider, $settings->mode, $settings->api_key, $settings->note, $settings->countries]);
        $this->assertSame('2027-01-02T09:30:00+00:00', $settings->starts_at?->toIso8601String());

        $this->save(['provider' => 'adyen', 'mode' => 'live', 'api_key' => '', 'note' => 'Kept', 'starts_at' => null])->assertInertiaFlash('toasts.0.status', 'success');
        $this->assertSame([self::NEW, 'Kept', null], [$this->settings()->api_key, $this->settings()->note, $this->settings()->starts_at]);
    }

    public function test_the_listeners_of_a_save_see_the_values_before_it(): void
    {
        $this->actingAs(Member::named('Manager'));
        $seen = [];
        Event::listen(function (SavingSettings $event) use (&$seen): void {
            $seen = [$event->originalValues?->get('provider'), $event->properties->get('provider')];
        });

        $this->save(['provider' => 'adyen', 'mode' => 'test']);

        $this->assertSame(['stripe', 'adyen'], $seen);
    }

    public function test_a_secret_is_encrypted_in_the_table_and_the_cache_and_masked_in_the_log(): void
    {
        $this->actingAs(Member::named('Manager'));

        $this->save(['provider' => 'adyen', 'mode' => 'test', 'api_key' => self::NEW]);

        $this->assertStringNotContainsString('sk_live_', (string) DB::table('settings')->pluck('payload'));
        $cached = Cache::get('settings.'.PaymentSettings::class);
        $this->assertStringContainsString('adyen', $cached);
        $this->assertStringNotContainsString('sk_live_', $cached);
        $entry = ActivityLogEntry::query()->where('event', 'page_saved')->sole();
        $this->assertTrue($entry->changed('api_key'));
        $this->assertStringNotContainsString('sk_live_', (string) json_encode($entry->toArray()));
    }

    public function test_a_save_that_another_overtook_writes_nothing(): void
    {
        $this->actingAs(Member::named('Manager'));
        $version = $this->version();
        $this->save(['provider' => 'stripe', 'mode' => 'test', 'note' => 'First']);
        $stale = $this->patch('/admin/payments', ['provider' => 'adyen', 'mode' => 'test', 'version' => $version]);

        $stale->assertInertiaFlash('conflict.version', $this->version());
        $this->assertStringNotContainsString('sk_live_', (string) json_encode(session()->all()));
        $this->assertSame(['stripe', 'First'], [(new PaymentSettings)->provider, (new PaymentSettings)->note]);
    }

    public function test_a_save_that_rolls_back_leaves_the_cache_as_it_was(): void
    {
        $this->actingAs(Member::named('Manager'));
        $this->assertSame('stripe', $this->settings()->provider);
        Event::listen(SettingsSaved::class, fn () => throw new RuntimeException('Refused.'));

        $this->save(['provider' => 'adyen', 'mode' => 'test', 'api_key' => self::NEW])->assertServerError();

        $this->assertSame(['stripe', self::OLD], [$this->settings()->provider, $this->settings()->api_key]);
        $this->assertSame('stripe', (new PaymentSettings)->provider);
    }

    public function test_a_locked_setting_refuses_a_change(): void
    {
        $this->actingAs(Member::named('Manager'));
        (new PaymentSettings)->lock('provider');

        $this->save(['provider' => 'adyen', 'mode' => 'test'])->assertInvalid(['provider' => 'This setting is locked.']);
        $this->save(['provider' => 'stripe', 'mode' => 'live'])->assertSessionHasNoErrors();

        $this->assertSame(['stripe', Mode::Live], [$this->settings()->provider, $this->settings()->mode]);
    }

    public function test_a_viewer_reads_the_settings_and_saves_none(): void
    {
        $this->actingAs(Member::named('Viewer'));

        $this->panel()->get('payments')->assertMissingProp('page.submit')->assertProp('record.provider', 'stripe')->assertMissingProp('record.version');
        $this->patch('/admin/payments', ['provider' => 'adyen', 'mode' => 'test', 'api_key' => self::NEW])->assertForbidden()->assertDontSee('sk_live_');

        $this->assertSame('stripe', $this->settings()->provider);
    }

    public function test_a_user_without_the_ability_gets_nothing_from_the_page_the_api_and_the_tools(): void
    {
        config(['app.debug' => true]);
        $member = Member::named('Reader');
        $this->actingAs($member);

        foreach ([$this->get('/admin/payments'), $this->patch('/admin/payments', ['provider' => 'adyen']), $this->post('/admin/payments/form-state', ['field' => 'provider'])] as $refused) {
            $this->assertContains($refused->status(), [403, 404, 405]);
            $this->assertHoldsNone($refused);
        }
        $home = $this->get('/admin')->assertDontSee('/admin/payments');
        $this->assertHoldsNone($home);

        // No page is a resource of the API's or of the tools, whoever asks.
        foreach (['Reader', 'Manager'] as $name) {
            $token = app(AccessTokens::class)->create('admin', Member::named($name), 'A script', Grant::make(...AiScope::cases()))->plainText;
            $mcp = $this->panel()->mcp($token);
            $this->assertSame([], preg_grep('/payment|setting/i', $mcp->tools()));
            $this->assertDoesNotMatchRegularExpression('/payment|webhook/i', (string) $mcp->tool('describe-resources')->getContent());
            foreach (['/admin/api', '/admin/api/openapi.json', '/admin/api/payments'] as $path) {
                $this->assertHoldsNone($this->get($path, ['Authorization' => "Bearer {$token}", 'Accept' => 'application/json']));
            }
        }
        $this->assertSame('stripe', (new PaymentSettings)->provider);
    }

    public function test_a_page_that_would_show_a_secret_is_refused(): void
    {
        config(['app.debug' => true]);
        $this->actingAs(Member::named('Manager'));

        $this->withoutExceptionHandling();
        $this->expectExceptionObject(new LogicException(OpenPage::class.' shows [webhook_secret], which '.PaymentSettings::class.' encrypts. Use a TextInput with password(), or leave it out.'));

        $this->get('/admin/open');
    }

    public function test_an_error_tells_no_secret(): void
    {
        $this->actingAs(Member::named('Manager'));
        $file = tempnam(sys_get_temp_dir(), 'log');
        config(['logging.default' => 'single', 'logging.channels.single.path' => $file]);
        Log::forgetChannel('single');
        DB::table('settings')->where('name', 'api_key')->update(['payload' => json_encode('of another key '.self::OLD)]);

        $this->assertHoldsNone($this->get('/admin/payments')->assertServerError());
        DB::table('settings')->where('name', 'api_key')->update(['payload' => 'null']);
        Event::listen(SettingsSaved::class, fn () => throw new RuntimeException('Refused.'));
        $this->assertHoldsNone($this->save(['provider' => 'adyen', 'mode' => 'test', 'api_key' => self::NEW])->assertServerError());

        $log = (string) file_get_contents((string) $file);
        $this->assertStringContainsString('Refused.', $log);
        $this->assertStringNotContainsString('sk_live_', $log);
    }

    public function test_each_tenant_has_settings_of_its_own(): void
    {
        [$first, $second] = [Store::query()->create(['name' => 'First']), Store::query()->create(['name' => 'Second'])];
        $this->actingAs(Member::named('Manager'));

        $this->patch("/stores/{$first->id}/store", ['theme' => 'dark', 'token' => self::NEW])->assertSessionHasNoErrors();

        $this->assertSame('dark', $this->panel('stores', $first)->get('store')->prop('record.theme'));
        $this->assertSame('light', $this->panel('stores', $second)->get('store')->prop('record.theme'));
        $tenants = app(CurrentTenant::class);
        $read = fn (): array => [app(StoreSettings::class)->theme, app(StoreSettings::class)->token];
        $this->assertSame(['dark', self::NEW], $tenants->run('stores', $first, $read));
        $this->assertSame(['light', null], $tenants->run('stores', $second, $read));
        $this->assertSame(['dark', self::NEW], $tenants->run('stores', $first, $read));
    }

    public function test_a_tenants_settings_are_read_and_saved_under_it_alone(): void
    {
        [$first, $second] = [Store::query()->create(['name' => 'First']), Store::query()->create(['name' => 'Second'])];
        $tenants = app(CurrentTenant::class);
        $held = $tenants->run('stores', $first, function (): StoreSettings {
            $settings = new StoreSettings;
            $settings->theme = 'dark';

            return $settings;
        });

        $this->assertThrows(fn () => $tenants->run('stores', $second, fn () => $held->save()), LogicException::class, 'was loaded for another tenant.');
        $this->assertThrows(fn () => $held->save(), LogicException::class, 'there is none here');
        $this->assertThrows(fn () => app(StoreSettings::class)->theme, LogicException::class, 'there is none here');
        $this->assertSame(0, DB::table('settings')->where('group', 'like', 'store%')->count());
    }

    public function test_every_text_is_in_vietnamese(): void
    {
        $texts = [];
        foreach ((array) glob(__DIR__.'/../src/*.php') as $file) {
            preg_match_all("/__\\('((?:[^'\\\\]|\\\\.)+)'/", (string) file_get_contents((string) $file), $found);
            $texts = [...$texts, ...$found[1]];
        }

        $this->assertNotSame([], $texts);
        $this->assertSame([], array_diff($texts, array_keys((array) json_decode((string) file_get_contents(__DIR__.'/../lang/vi.json'), true))));
    }

    private function settings(): PaymentSettings
    {
        // As the next request has it.
        $this->app?->forgetScopedInstances();

        return app(PaymentSettings::class);
    }

    private function version(): string
    {
        return app(PaymentsPage::class)->version();
    }

    /**
     * @param  array<string, mixed>  $values
     * @return TestResponse<Response>
     */
    private function save(array $values): TestResponse
    {
        return $this->patch('/admin/payments', [...$values, 'version' => $this->version()]);
    }

    /** @param TestResponse<Response> $response */
    private function assertHoldsNone(TestResponse $response): void
    {
        foreach (['sk_live_', 'stripe', 'webhook_secret', 'api_key'] as $held) {
            $this->assertStringNotContainsString($held, (string) $response->getContent());
        }
    }
}
