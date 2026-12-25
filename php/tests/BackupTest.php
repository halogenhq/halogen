<?php

declare(strict_types=1);

namespace Halogen\Backup\Tests;

use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Backup\Archive;
use Halogen\Backup\ArchiveResource;
use Halogen\Backup\Backup;
use Halogen\Backup\DestinationCards;
use Halogen\Backup\Destinations;
use Halogen\Backup\LastRun;
use Halogen\Panel;
use Halogen\React\React;
use Halogen\Schema\AiScope;
use Halogen\Schema\Status;
use Halogen\Testing\ResourceTester;
use Halogen\Widgets\NoFilters;
use Halogen\Widgets\StatsOverviewWidget;
use Illuminate\Console\CacheCommandMutex;
use Illuminate\Filesystem\FilesystemAdapter;
use Illuminate\Notifications\DatabaseNotification;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Exceptions;
use Illuminate\Support\Facades\Log;
use Illuminate\Support\Facades\Storage;
use Illuminate\Testing\TestResponse;
use RuntimeException;
use Spatie\Backup\Commands\BackupCommand;
use Spatie\Backup\Events\BackupHasFailed;
use Spatie\Backup\Events\BackupWasSuccessful;
use Spatie\Backup\Events\HealthyBackupWasFound;
use Spatie\Backup\Events\UnhealthyBackupWasFound;
use Symfony\Component\HttpFoundation\Response;

final class BackupTest extends TestCase
{
    // What only those who see the backups may read, and what nobody may, `vault_` in hexadecimal too. Short, since a
    // trace cuts a longer argument.
    private const array HIDDEN = ['vault_eu', 'vault_us', '-01-00-00', '.zip', 'disk_key_57', 'zip_pass_19', 'disk_error_8', '7661756c745f'];

    private FilesystemAdapter $europe;

    private FilesystemAdapter $america;

    protected function setUp(): void
    {
        parent::setUp();
        $this->travelTo('2026-12-24 08:00:00');
        $this->europe = Storage::fake('vault_eu', ['key' => 'disk_key_57']);
        $this->america = Storage::fake('vault_us');
        $this->europe->put('shop/2026-12-22-01-00-00.zip', 'an older archive');
        $this->europe->put('shop/2026-12-24-01-00-00.zip', 'the newest archive');
        $this->europe->put('other/2026-12-24-02-00-00.zip', 'of another backup');
        $this->america->put('shop/2026-12-20-01-00-00.zip', 'a stale archive');
    }

    public function test_the_plugin_conforms(): void
    {
        $this->assertPluginConforms('backup');
        $this->assertPanelBoots();
    }

    public function test_the_list_has_the_archives_of_every_destination_newest_first(): void
    {
        $this->actingAs(Member::named('Viewer'));

        $page = $this->archives()->index();

        $this->assertSame(
            [['2026-12-24-01-00-00.zip', 'vault_eu', 18], ['2026-12-22-01-00-00.zip', 'vault_eu', 16], ['2026-12-20-01-00-00.zip', 'vault_us', 15]],
            array_map(fn (array $row): array => [$row['name'], $row['disk'], $row['size']], $page->prop('records.data')),
        );
        $this->panel()->get('backups?sort=size&search=vault_eu')->assertProp('records.data.0.name', '2026-12-22-01-00-00.zip')->assertProp('records.total', 2);
    }

    public function test_a_card_says_what_is_wrong_with_each_destination_and_the_sidebar_counts_them(): void
    {
        $this->actingAs(Member::named('Viewer'));

        [$europe, $america] = $this->cards();

        $this->assertSame(['shop on vault_eu', 'Healthy', 'success'], [$europe['label'], $europe['value'], $europe['color']]);
        $this->assertSame('The newest archive was made :newest, and the archives take :size.', $europe['description']);
        $this->assertStringStartsWith('2026-12-24T01:00:00', $europe['descriptionValues']['newest']['value']);
        $this->assertSame(34, $europe['descriptionValues']['size']['value']);
        $this->assertSame(['shop on vault_us', 'Unhealthy', 'danger'], [$america['label'], $america['value'], $america['color']]);
        $this->assertStringStartsWith('The newest archive is older than the monitor allows. The newest archive', $america['description']);
        $this->assertSame('1', $this->badge());

        event(new HealthyBackupWasFound('vault_us', 'shop'));
        $this->assertNull($this->badge());
        event(new UnhealthyBackupWasFound('vault_eu', 'shop', collect()));
        event(new UnhealthyBackupWasFound('vault_eu', 'shop', collect()));
        $this->assertSame('1', $this->badge());
    }

    public function test_a_disk_that_fails_and_a_check_of_the_applications_own_leave_what_they_say_to_the_log(): void
    {
        $log = $this->log();
        $this->breakDisk();
        $this->monitor([['name' => 'shop', 'disks' => ['vault_eu', 'vault_us'], 'health_checks' => [OddDayCheck::class]]]);
        $this->actingAs(Member::named('Viewer'));

        [$europe, $america] = $this->cards();

        $this->assertSame(['Unreachable', "The disk can't be read. The log has the details."], [$europe['value'], $europe['description']]);
        $this->assertStringStartsWith("The destination fails one of the application's own checks. The log has the details.", $america['description']);
        $page = (string) json_encode([$europe, $america]).$this->get('/admin/backups')->assertOk()->getContent();
        foreach (['disk_error_8', 'disk_key_57', 'own_check_42'] as $told) {
            $this->assertStringNotContainsString($told, $page);
        }
        $written = (string) file_get_contents($log);
        $this->assertStringContainsString('disk_error_8', $written);
        $this->assertStringContainsString('own_check_42', $written);
        $this->assertStringNotContainsString('disk_key_57', $written);
        $this->assertStringNotContainsString('#0 ', $written);
    }

    public function test_the_disks_are_read_once_a_minute(): void
    {
        $this->actingAs(Member::named('Viewer'));
        $this->archives()->index()->assertProp('records.total', 3);
        $this->europe->put('shop/2026-12-24-07-00-00.zip', 'made elsewhere');

        $this->archives()->index()->assertProp('records.total', 3);
        $this->travel(61)->seconds();
        $this->archives()->index()->assertProp('records.total', 4);
    }

    public function test_an_application_that_monitors_nothing_is_told_so(): void
    {
        $this->monitor([]);
        $this->actingAs(Member::named('Viewer'));

        $this->assertSame([], $this->cards());
        $this->archives()->index()->assertProp('records.total', 0);
    }

    public function test_a_user_without_the_ability_gets_nothing_from_the_page_the_api_the_tools_and_the_log(): void
    {
        config(['app.debug' => true]);
        $this->actingAs(Member::named('Manager'));
        $url = $this->downloadUrl($this->key());
        $this->download($url)->assertOk();
        $again = $this->downloadUrl($this->key());
        $older = $this->key('2026-12-22-01-00-00.zip');
        $this->archives()->callAction('delete', $older)->assertSaved();
        $this->assertSame(2, ActivityLogEntry::query()->count());
        $this->breakDisk('vault_us');
        $key = $this->key();
        // What the log keeps of a refusal, others may read.
        $this->flushSession();
        $this->actingAs(Member::named('Viewer'));
        $this->archives()->callAction('delete', $key)->assertForbidden();

        foreach (['Reader', 'Stray'] as $name) {
            $this->flushSession();
            $this->actingAs($member = Member::named($name));
            $this->confirmPassword();
            foreach ([
                $this->get('/admin/backups'),
                $this->get("/admin/backups/{$key}"),
                $this->archives()->callAction('download-archive', $key),
                $this->archives()->callAction('delete', $key),
                $this->archives()->callResourceAction('back-up-now'),
                $this->archives()->callBulkAction('delete', [$key]),
                $this->archives()->export(),
                $this->download($again),
            ] as $at => $refused) {
                $this->assertContains($refused->status(), [403, 404, 405], "{$name}'s request {$at}");
                $this->assertTellsNothing($refused);
            }
            foreach (['/admin', '/admin/activity', '/admin/global-search?search=2026'] as $path) {
                $this->assertTellsNothing($this->get($path));
            }

            $token = app(AccessTokens::class)->create('admin', $member, 'A script', Grant::make(...AiScope::cases()))->plainText;
            $mcp = $this->panel()->mcp($token);
            $this->assertStringNotContainsString('backups', (string) $mcp->tool('describe-resources')->assertOk()->getContent());
            foreach ([$mcp->tool('list-records', ['resource' => 'backups']), $mcp->tool('get-record', ['resource' => 'backups', 'key' => $key])] as $refused) {
                $refused->assertJsonPath('result.isError', true);
                $this->assertTellsNothing($refused);
            }
            foreach (['/admin/api', '/admin/api/openapi.json', '/admin/api/backups', "/admin/api/backups/{$key}"] as $path) {
                $this->assertTellsNothing($this->get($path, ['Authorization' => "Bearer {$token}", 'Accept' => 'application/json']));
            }
        }

        $this->europe->assertExists('shop/2026-12-24-01-00-00.zip');
        $this->assertDatabaseCount('jobs', 0);
    }

    public function test_a_tool_lists_the_archives_for_who_sees_them_and_gives_no_file(): void
    {
        $token = app(AccessTokens::class)->create('admin', Member::named('Manager'), 'A script', Grant::make(...AiScope::cases()))->plainText;
        $mcp = $this->panel()->mcp($token);

        $this->assertSame(['describe-resources', 'list-records', 'get-record'], $mcp->tools());
        $this->assertStringContainsString('backups', (string) $mcp->tool('describe-resources')->getContent());
        $mcp->tool('list-records', ['resource' => 'backups'])->assertJsonCount(3, 'result.structuredContent.records');
        $this->assertStringNotContainsString('the newest archive', (string) $mcp->tool('get-record', ['resource' => 'backups', 'key' => $this->key()])->assertJsonPath('result.isError', false)->getContent());
    }

    public function test_a_viewer_sees_the_archives_and_changes_and_downloads_none(): void
    {
        $this->actingAs(Member::named('Viewer'));
        $this->confirmPassword();
        $key = $this->key('2026-12-22-01-00-00.zip');

        $this->archives()->callAction('download-archive', $key)->assertForbidden();
        $this->archives()->callAction('delete', $key)->assertForbidden();
        $this->archives()->callResourceAction('back-up-now')->assertForbidden();

        $this->europe->assertExists('shop/2026-12-22-01-00-00.zip');
        $this->assertDatabaseCount('jobs', 0);
    }

    public function test_a_download_asks_for_the_password_and_streams_the_archive_once(): void
    {
        $this->actingAs(Member::named('Manager'));
        $key = $this->key();

        $this->archives()->callAction('download-archive', $key)->assertRedirect('/admin/confirm-password');
        $url = $this->downloadUrl($key);
        $file = $this->download($url)->assertOk()->assertDownload('2026-12-24-01-00-00.zip');

        $this->assertSame('the newest archive', $file->streamedContent());
        $this->assertSame('18', $file->headers->get('Content-Length'));
        $this->download($url)->assertNotFound();
    }

    public function test_an_archive_that_is_gone_or_never_was_listed_is_not_found(): void
    {
        $this->actingAs(Member::named('Manager'));
        $this->confirmPassword();
        $key = $this->key('2026-12-22-01-00-00.zip');
        foreach (['vault_eu:other/2026-12-24-02-00-00.zip', 'vault_eu:shop/../other/2026-12-24-02-00-00.zip', 'local:.env'] as $path) {
            $forged = Archive::idOf(...explode(':', $path));
            $this->archives()->callAction('download-archive', $forged)->assertNotFound();
            $this->archives()->callAction('delete', $forged)->assertNotFound();
        }

        $url = $this->downloadUrl($key);
        $this->europe->delete('shop/2026-12-22-01-00-00.zip');

        $this->download($url)->assertNotFound();
        $this->archives()->callAction('delete', $key)->assertNotFound();
        $this->europe->assertExists('other/2026-12-24-02-00-00.zip');
    }

    public function test_the_newest_archive_of_a_destination_stays(): void
    {
        $this->actingAs(Member::named('Manager'));
        $older = $this->key('2026-12-22-01-00-00.zip');

        $this->archives()->callAction('delete', $this->key())->assertForbidden();
        // The one that was the newest goes after the list was read.
        $this->europe->delete('shop/2026-12-24-01-00-00.zip');
        $this->archives()->callAction('delete', $older);

        $this->europe->assertExists('shop/2026-12-22-01-00-00.zip');
    }

    public function test_a_delete_removes_an_older_archive_and_the_log_keeps_it(): void
    {
        $this->actingAs(Member::named('Manager'));

        $this->archives()->callAction('delete', $this->key('2026-12-22-01-00-00.zip'))->assertSaved();

        $this->europe->assertMissing('shop/2026-12-22-01-00-00.zip');
        $this->archives()->index()->assertProp('records.total', 2);
        $this->panel()->get('activity')->assertProp('records.data.0.event', 'deleted')->assertProp('records.data.0.actor', 'Manager');
    }

    public function test_back_up_now_makes_a_whole_backup_on_its_queue_one_at_a_time(): void
    {
        $this->actingAs($manager = Member::named('Manager'));
        event(new BackupHasFailed(new RuntimeException('disk_error_8')));

        $this->archives()->callResourceAction('back-up-now')->assertNotified(Status::Info);
        $this->assertSame(['backups'], DB::table('jobs')->pluck('queue')->all());
        $this->archives()->callResourceAction('back-up-now')->assertNotified(Status::Warning);
        $this->assertDatabaseCount('jobs', 1);
        $this->work();

        $this->europe->assertExists('shop/2026-12-24-08-00-00.zip');
        $this->assertSame(['The backup is made.'], $this->told($manager));
        $this->assertSame([], $this->lastRun());
        $this->archives()->index()->assertProp('records.total', 4);
    }

    public function test_back_up_now_runs_five_times_an_hour(): void
    {
        $this->actingAs(Member::named('Manager'));
        foreach (range(1, 5) as $ignored) {
            $this->archives()->callResourceAction('back-up-now')->assertNotified(Status::Info);
            $this->work();
        }

        $this->archives()->callResourceAction('back-up-now');

        $this->assertDatabaseCount('jobs', 0);
    }

    public function test_back_up_now_makes_none_beside_a_scheduled_run(): void
    {
        $this->actingAs($manager = Member::named('Manager'));
        $command = app(BackupCommand::class);
        $this->assertTrue(app(CacheCommandMutex::class)->create($command));

        $this->archives()->callResourceAction('back-up-now');
        $this->work();

        $this->assertSame(['No backup was made: another one was running.'], $this->told($manager));
        $this->europe->assertMissing('shop/2026-12-24-08-00-00.zip');
        $this->assertSame([], $this->lastRun());
    }

    public function test_a_run_that_fails_says_so_and_leaves_its_error_to_the_log(): void
    {
        $log = $this->log();
        $this->breakDisk();
        $this->actingAs($manager = Member::named('Manager'));

        $this->archives()->callResourceAction('back-up-now');
        $this->work();

        $this->assertSame(['The backup failed.'], $this->told($manager));
        $kept = (string) json_encode([DB::table('notifications')->get(), ActivityLogEntry::query()->get(), DB::table('job_batches')->get(), DB::table('failed_jobs')->get()]);
        foreach (['disk_error_8', 'disk_key_57', 'zip_pass_19'] as $told) {
            $this->assertStringNotContainsString($told, $kept);
        }
        $written = (string) file_get_contents($log);
        $this->assertStringContainsString('Backup failed because', $written);
        $this->assertStringNotContainsString('disk_key_57', $written);
        $this->assertStringNotContainsString('zip_pass_19', $written);
    }

    public function test_a_failed_run_shows_until_one_succeeds(): void
    {
        $this->actingAs(Member::named('Viewer'));
        $this->assertSame([], $this->lastRun());

        event(new BackupHasFailed(new RuntimeException('disk_error_8')));
        event(new BackupHasFailed(new RuntimeException('disk_error_8'), 'vault_eu', 'shop'));

        $run = $this->widget(LastRun::class)[0];
        $this->assertSame(['Failed', 'It failed :failed. The log has the error.'], [$run['value'], $run['description']]);
        $this->assertStringStartsWith('2026-12-24T08:00:00', $run['descriptionValues']['failed']['value']);
        [$europe] = $this->cards();
        $this->assertSame('Unhealthy', $europe['value']);
        $this->assertStringStartsWith('The last run failed :failed. The log has the details.', $europe['description']);

        event(new BackupWasSuccessful('vault_eu', 'shop'));

        $this->assertSame([], $this->lastRun());
        $this->assertSame('Healthy', $this->cards()[0]['value']);
    }

    public function test_an_archive_that_its_disk_keeps_or_does_not_give_is_an_error_that_tells_nothing(): void
    {
        config(['app.debug' => false]);
        Exceptions::fake();
        $this->actingAs(Member::named('Manager'));
        $key = $this->key('2026-12-22-01-00-00.zip');
        $url = $this->downloadUrl($key);
        $directory = $this->europe->path('shop');
        chmod($directory.'/2026-12-22-01-00-00.zip', 0);
        chmod($directory, 0555);

        try {
            $refused = [$this->download($url), $this->archives()->callAction('delete', $key)];
        } finally {
            chmod($directory, 0755);
            chmod($directory.'/2026-12-22-01-00-00.zip', 0644);
        }

        foreach ($refused as $answer) {
            $this->assertStringNotContainsString($directory, (string) $answer->getContent());
        }
        Exceptions::assertReportedCount(2);
        $this->europe->assertExists('shop/2026-12-22-01-00-00.zip');
        $this->assertSame(0, ActivityLogEntry::query()->where('event', 'deleted')->count());
    }

    public function test_the_settings_place_the_page_and_limit_a_run(): void
    {
        $plugin = Backup::make()->navigationGroup('Administration')->timeout(1800);
        $panel = Panel::make('beside')->renderer(React::class)->accessFor('open-admin')->databaseNotifications()->plugins([$plugin])->definition();

        $this->assertSame([ArchiveResource::class], $panel->resources);
        $this->assertSame(['Administration', 1800], [$plugin->navigationGroup, $plugin->timeout]);
    }

    public function test_every_text_has_its_vietnamese(): void
    {
        $texts = [];
        foreach ((array) glob(__DIR__.'/../src/*.php') as $file) {
            preg_match_all('/(?:__|trans_choice)\((\'(?:[^\'\\\\]|\\\\.)*\'|"(?:[^"\\\\]|\\\\.)*")/', (string) file_get_contents((string) $file), $found);
            $texts = [...$texts, ...array_map(fn (string $text): string => substr($text, 1, -1), $found[1])];
        }

        $this->assertEqualsCanonicalizing(array_values(array_unique($texts)), array_keys((array) json_decode((string) file_get_contents(__DIR__.'/../lang/vi.json'), true)));
    }

    private function archives(): ResourceTester
    {
        return $this->panel()->resource(ArchiveResource::class);
    }

    private function key(string $name = '2026-12-24-01-00-00.zip'): string
    {
        foreach (app(Destinations::class)->all() as $destination) {
            foreach ($destination->archives() as $archive) {
                if ($archive->name === $name) {
                    return $archive->archive_id;
                }
            }
        }
        $this->fail("No destination has {$name}.");
    }

    /** @return list<array<string, mixed>> */
    private function cards(): array
    {
        return $this->widget(DestinationCards::class);
    }

    /** @return list<array<string, mixed>> */
    private function lastRun(): array
    {
        return $this->widget(LastRun::class);
    }

    /**
     * @param  class-string<StatsOverviewWidget<NoFilters>>  $widget
     * @return list<array<string, mixed>>
     */
    private function widget(string $widget): array
    {
        $stats = $this->panel()->widgetData($widget, 'backups')['stats'];

        return array_values(is_array($stats) ? $stats : []);
    }

    private function badge(): ?string
    {
        $page = $this->panel()->get('backups');

        return $this->get('/admin/backups', [
            'X-Inertia' => 'true',
            'X-Inertia-Version' => $page->version,
            'X-Inertia-Partial-Component' => $page->component,
            'X-Inertia-Partial-Data' => 'navigationBadges',
        ])->json('props.navigationBadges./admin/backups.label');
    }

    private function confirmPassword(): void
    {
        $this->post('/admin/confirm-password', ['password' => 'secret-password'])->assertRedirect();
    }

    private function downloadUrl(string $key): string
    {
        $this->confirmPassword();

        return (string) $this->archives()->callAction('download-archive', $key)->assertStatus(409)->headers->get('X-Inertia-Location');
    }

    /** @return TestResponse<Response> */
    private function download(string $url): TestResponse
    {
        return $this->panel()->download($url);
    }

    private function work(): void
    {
        Artisan::call('queue:work', ['--queue' => 'backups,default', '--sleep' => 0, '--stop-when-empty' => true]);
    }

    /** @return list<string> The titles of what the bell holds. */
    private function told(Member $member): array
    {
        return array_values($member->notifications()->get()->map(fn (DatabaseNotification $kept): string => $kept->getAttribute('data')['title'])->all());
    }

    /** A disk whose driver can't be made, as with a wrong key. */
    private function breakDisk(string $name = 'vault_eu'): void
    {
        Storage::extend('broken', fn (): never => throw new RuntimeException('disk_error_8'));
        config(["filesystems.disks.{$name}" => ['driver' => 'broken', 'key' => 'disk_key_57']]);
        Storage::forgetDisk($name);
        app(Destinations::class)->forget();
    }

    /** @param list<array<string, mixed>> $backups */
    private function monitor(array $backups): void
    {
        config(['backup.monitor_backups' => $backups]);
        $this->app?->forgetScopedInstances();
    }

    private function log(): string
    {
        $file = (string) tempnam(sys_get_temp_dir(), 'log');
        config(['logging.default' => 'single', 'logging.channels.single.path' => $file]);
        Log::forgetChannel('single');

        return $file;
    }

    /** @param TestResponse<Response> $response */
    private function assertTellsNothing(TestResponse $response): void
    {
        foreach (self::HIDDEN as $hidden) {
            $this->assertStringNotContainsString($hidden, (string) $response->getContent(), "It tells {$hidden}.");
        }
    }
}
