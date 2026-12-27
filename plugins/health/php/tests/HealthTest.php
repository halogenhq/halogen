<?php

declare(strict_types=1);

namespace Halogen\Health\Tests;

use Halogen\Health\HealthChecks;
use Halogen\Health\HealthSummary;
use Halogen\Health\RunHealthChecks;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Exceptions;
use Illuminate\Testing\TestResponse;
use RuntimeException;
use Spatie\Health\Checks\Checks\CacheCheck;
use Spatie\Health\Checks\Checks\DatabaseCheck;
use Spatie\Health\Checks\Checks\DebugModeCheck;
use Spatie\Health\Checks\Checks\EnvironmentCheck;
use Spatie\Health\Checks\Checks\OptimizedAppCheck;
use Spatie\Health\Checks\Checks\ScheduleCheck;
use Spatie\Health\Checks\Checks\UsedDiskSpaceCheck;
use Spatie\Health\Checks\Result;
use Spatie\Health\Facades\Health;
use Spatie\Health\Models\HealthCheckResultHistoryItem;
use Spatie\Health\ResultStores\InMemoryHealthResultStore;
use Symfony\Component\HttpFoundation\Response;

final class HealthTest extends TestCase
{
    public function test_the_plugin_conforms(): void
    {
        $this->assertPluginConforms('health');
    }

    public function test_the_page_is_empty_before_the_first_run(): void
    {
        $this->actingAs(Member::who(sees: true, runs: true));

        $this->panel()->get('health')
            ->assertWidgetVisible(HealthChecks::class)
            ->assertPageActionEnabled(RunHealthChecks::class)
            ->assertProp('table.records.total', 0);
        $this->assertSame([], $this->cards());
        $this->assertSame('No results yet', $this->panel()->widgetData(HealthChecks::class, 'health')['emptyState']['heading']);
        $this->assertSame([], $this->badges());
        $this->assertSame('No results yet', $this->summary()['value']);
    }

    public function test_running_the_checks_shows_their_results_and_keeps_the_run(): void
    {
        $this->registerChecks();
        $this->actingAs(Member::who(sees: true, runs: true));

        $this->runChecks()->assertRedirect('/admin/health')->assertInertiaFlash('toasts.0.title', '1 check needs attention.');

        $this->assertSame([['Replica', '3 ms', null], ['Database', 'Healthy', null], ['Disk', '82%', 'Clear the logs.']], $this->cards());
        $this->panel()->get('health')
            ->assertProp('table.records.total', 1)
            ->assertProp('table.records.data.0.status', 'warning')
            ->assertProp('table.resource.table.columns.1.labels', [['label' => 'Passed', 'value' => 'passed'], ['label' => 'Warning', 'value' => 'warning'], ['label' => 'Failed', 'value' => 'failed']])
            ->assertProp('table.resource.table.columns.1.colors', [['color' => 'success', 'value' => 'passed'], ['color' => 'warning', 'value' => 'warning'], ['color' => 'danger', 'value' => 'failed']])
            ->assertProp('table.records.data.0.problems', 'Disk');
        $this->assertSame(['/admin/health' => ['label' => '1', 'color' => 'danger']], $this->badges());
        $summary = $this->summary();
        $this->assertSame(['Checks that need attention', 1, 'Disk'], [$summary['label'], $summary['value'], $summary['description']]);
        $this->assertStringEndsWith('/admin/health', $summary['url']);
    }

    public function test_what_the_built_in_checks_find_reads_in_the_readers_language(): void
    {
        app()->setLocale('vi');
        config(['app.debug' => true, 'database.connections.gone' => ['driver' => 'sqlite', 'database' => '/gone/health.sqlite']]);
        Health::checks([
            DatabaseCheck::new()->connectionName('gone'),
            DebugModeCheck::new(),
            EnvironmentCheck::new(),
            OptimizedAppCheck::new()->checkConfig(),
            ScheduleCheck::new(),
            UsedDiskSpaceCheck::new()->warnWhenUsedSpaceIsAbovePercentage(-1)->failWhenUsedSpaceIsAbovePercentage(100),
            // Of the application's own, one under a built-in check's name.
            Finds::that('Cache', fn (): Result => Result::make()->failed('Half of the reads miss.')->shortSummary('50%')),
            Finds::that('Search', fn (): Result => throw new RuntimeException('The index is gone.')),
            DatabaseCheck::new()->name('Archive')->label('Primary database'),
        ]);
        $this->actingAs(Member::who(sees: true, runs: true));

        $this->runChecks()->assertInertiaFlash('toasts.0.title', '8 kiểm tra cần chú ý.');

        $cards = $this->cards();
        $used = rtrim($cards[5][1], '%');
        $this->assertSame([
            ['Cơ sở dữ liệu', 'Đang lỗi', 'Không kết nối được với cơ sở dữ liệu.'],
            ['Chế độ gỡ lỗi', 'Bật', 'Chế độ gỡ lỗi đang bật, nhưng cần tắt.'],
            ['Môi trường', 'testing', 'Môi trường đang là testing, nhưng cần là production.'],
            ['Tối ưu hóa ứng dụng', 'Đang lỗi', 'Cấu hình chưa được lưu vào bộ nhớ đệm.'],
            ['Lịch chạy', 'Đang lỗi', 'Gần đây lịch tác vụ không chạy.'],
            ['Dung lượng đĩa đã dùng', "{$used}%", "Đĩa sắp đầy (đã dùng {$used}%)."],
            ['Bộ nhớ đệm', '50%', 'Half of the reads miss.'],
            ['Search', 'Chưa chạy xong', 'Nhật ký có ghi lỗi.'],
            ['Primary database', 'Ổn định', null],
        ], $cards);
        $this->panel()->get('health')->assertProp('table.resource.table.heading', 'Các lần chạy');
    }

    public function test_a_run_is_as_bad_as_its_worst_check(): void
    {
        Health::checks([
            Finds::that('Mail', fn (): Result => Result::make()->warning('Slow.')),
            Finds::that('Search', fn (): Result => Result::make()->failed('Down.')),
            CacheCheck::new()->if(false),
        ]);
        $this->actingAs(Member::who(sees: true, runs: true));

        $this->runChecks();

        $this->panel()->get('health')
            ->assertProp('table.records.data.0.status', 'failed')
            ->assertProp('table.records.data.0.problems', 'Mail, Search');
        $this->assertSame(['Cache', 'Skipped', null], $this->cards()[2]);
    }

    public function test_the_history_lists_the_runs_newest_first_a_page_at_a_time(): void
    {
        $this->registerChecks();
        $this->actingAs(Member::who(sees: true, runs: true));
        for ($run = 0; $run < 11; $run++) {
            Artisan::call('health:check');
        }

        $newest = $this->runs('');
        $oldest = $this->runs('?table[page]=2');

        $this->assertCount(10, $newest);
        $sorted = $newest;
        rsort($sorted);
        $this->assertSame($sorted, $newest);
        $this->assertCount(1, $oldest);
        $this->assertLessThan($newest[9], $oldest[0]);
    }

    public function test_the_history_is_empty_where_no_store_keeps_it(): void
    {
        $this->registerChecks();
        Artisan::call('health:check');
        config(['health.result_stores' => [InMemoryHealthResultStore::class]]);
        $this->actingAs(Member::who(sees: true, runs: true));

        $this->panel()->get('health')->assertProp('table.records.total', 0);
    }

    public function test_a_user_runs_the_checks_five_times_a_minute(): void
    {
        $this->registerChecks();
        $this->actingAs(Member::who(sees: true, runs: true));
        for ($run = 0; $run < 5; $run++) {
            $this->runChecks()->assertRedirect();
        }

        $this->runChecks()->assertTooManyRequests()->assertHeader('Retry-After');

        $this->assertSame(5, HealthCheckResultHistoryItem::query()->distinct()->count('batch'));
    }

    public function test_a_run_while_the_checks_are_paused_says_so(): void
    {
        $this->registerChecks();
        Artisan::call('health:pause');
        $this->actingAs(Member::who(sees: true, runs: true));

        $this->runChecks()->assertInertiaFlash('toasts.0.title', 'The checks are paused.');

        $this->assertSame(0, HealthCheckResultHistoryItem::query()->count());
    }

    public function test_a_run_that_fails_is_reported_and_says_so(): void
    {
        Exceptions::fake();
        $this->registerChecks();
        config(['health.result_stores' => [RefusingStore::class]]);
        $this->actingAs(Member::who(sees: true, runs: true));

        $this->runChecks()->assertInertiaFlash('toasts.0.title', "The checks didn't finish.");

        Exceptions::assertReported(fn (RuntimeException $error): bool => $error->getMessage() === 'The disk is full.');
    }

    public function test_a_user_who_sees_the_results_and_cant_run_the_checks(): void
    {
        $this->registerChecks();
        $this->actingAs(Member::who(sees: true, runs: false));

        $this->panel()->get('health')->assertWidgetVisible(HealthChecks::class)->assertPageActionHidden(RunHealthChecks::class);
        $this->runChecks()->assertForbidden();

        $this->assertSame(0, HealthCheckResultHistoryItem::query()->count());
    }

    public function test_a_user_who_cant_see_the_results_gets_none_of_them(): void
    {
        $this->registerChecks();
        $this->actingAs(Member::who(sees: false, runs: true));

        $this->panel()->get('health')->assertForbidden();
        $this->runChecks()->assertForbidden();
        $this->panel()->get()->assertWidgetHidden(HealthSummary::class);

        $this->assertSame(0, HealthCheckResultHistoryItem::query()->count());
    }

    private function registerChecks(): void
    {
        Health::checks([
            Finds::that('Replica', fn (): Result => Result::make()->shortSummary('3 ms')),
            DatabaseCheck::new(),
            Finds::that('Disk', fn (): Result => Result::make()->warning('Clear the logs.')->shortSummary('82%')),
        ]);
    }

    /** @return TestResponse<Response> */
    private function runChecks(): TestResponse
    {
        return $this->from('/admin/health')->post('/admin/health/actions/run-health-checks');
    }

    /** @return list<array{string, string, string|null}> */
    private function cards(): array
    {
        return array_values(array_map(fn (array $stat): array => [(string) $stat['label'], (string) $stat['value'], $stat['description'] ?? null], $this->panel()->widgetData(HealthChecks::class, 'health')['stats']));
    }

    /** @return array<string, mixed> */
    private function summary(): array
    {
        return $this->panel()->widgetData(HealthSummary::class)['stats'][0];
    }

    /** @return array<string, mixed> */
    private function badges(): array
    {
        $page = $this->panel()->get('health');

        return $this->get('/admin/health', [
            'X-Inertia' => 'true',
            'X-Inertia-Version' => $page->version,
            'X-Inertia-Partial-Component' => $page->component,
            'X-Inertia-Partial-Data' => 'navigationBadges',
        ])->json('props.navigationBadges');
    }

    /** @return list<int> */
    private function runs(string $query): array
    {
        return array_column((array) $this->panel()->get("health{$query}")->prop('table.records.data'), 'id');
    }
}
