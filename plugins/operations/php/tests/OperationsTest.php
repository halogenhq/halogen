<?php

declare(strict_types=1);

namespace Halogen\Operations\Tests;

use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Operations\BatchResource;
use Halogen\Operations\CancelBatch;
use Halogen\Operations\FailedJobResource;
use Halogen\Operations\Operations;
use Halogen\Operations\QueueSizes;
use Halogen\Operations\QueuesPage;
use Halogen\Operations\RetryBatch;
use Halogen\Operations\RetryJob;
use Halogen\Operations\RetryJobs;
use Halogen\Operations\SchedulePage;
use Halogen\Panel;
use Halogen\React\React;
use Halogen\Testing\ResourceTester;
use Illuminate\Console\Scheduling\Schedule;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Exceptions;
use Illuminate\Support\Str;
use LogicException;
use RuntimeException;
use Spatie\ScheduleMonitor\Models\MonitoredScheduledTask;

final class OperationsTest extends TestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        [SendIssue::$isAnswering, SendIssue::$sent] = [false, []];
        $this->actingAs(Member::who(sees: true, manages: true));
    }

    public function test_the_plugin_conforms(): void
    {
        $this->assertPluginConforms('operations');
        $this->assertPanelBoots();
    }

    public function test_a_card_counts_each_queue_and_one_that_does_not_answer_leaves_the_others_theirs(): void
    {
        Exceptions::fake();
        $this->travelTo('2026-12-24 08:00:00');
        SendIssue::dispatch();
        $this->travelTo('2026-12-24 08:30:00');
        SendIssue::dispatch();
        SendIssue::dispatch()->delay(600);
        DB::table('jobs')->insert(['queue' => 'default', 'payload' => '{}', 'attempts' => 1, 'reserved_at' => now()->getTimestamp(), 'available_at' => now()->getTimestamp(), 'created_at' => now()->getTimestamp()]);

        [$database, $redis] = $this->cards();

        $this->assertSame(['default on database', 2], [$database['label'], $database['value']]);
        $this->assertSame('Delayed: 1. Running: 1. The oldest was queued :oldest.', $database['description']);
        $this->assertStringStartsWith('2026-12-24T08:00:00', $database['descriptionValues']['oldest']['value']);
        $this->assertSame(['mail on redis', 'No answer', 'danger'], [$redis['label'], $redis['value'], $redis['color']]);
        $this->cards();
        Exceptions::assertReportedCount(1);
        $this->travel(61)->minutes();
        $this->cards();
        Exceptions::assertReportedCount(2);
    }

    public function test_a_connection_that_keeps_no_jobs_has_no_card(): void
    {
        Exceptions::fake();
        config(['queue.default' => 'sync']);

        $this->assertSame(['mail on redis'], array_column($this->cards(), 'label'));
    }

    public function test_the_list_of_failed_jobs_tells_no_payload_and_no_error(): void
    {
        $payload = ['uuid' => $id = (string) Str::uuid(), 'displayName' => SendIssue::class, 'data' => ['command' => 'reset-link-token']];
        $this->app?->make('queue.failer')->log('database', 'default', (string) json_encode($payload), new RuntimeException('The mail server refused the issue.'));

        $page = $this->failedJobs()->index()->assertProp('records.total', 1)
            ->assertProp('records.data.0.job', SendIssue::class)
            ->assertProp('records.data.0.queue', 'default')
            ->assertProp('records.data.0.connection', 'database');

        $this->assertStringNotContainsString('refused', (string) json_encode($page->prop('records')));
        $this->assertStringNotContainsString('reset-link-token', (string) json_encode($page->prop('records')));
        $shown = (string) json_encode($this->failedJobs()->show($id)->props);
        $this->assertStringContainsString('The mail server refused the issue.', $shown);
        $this->assertStringNotContainsString('reset-link-token', $shown);
        $this->assertSame(['/admin/failed-jobs' => ['label' => '1', 'color' => 'danger']], $this->badges());
    }

    public function test_failed_jobs_are_searched_sorted_and_paged_where_each_provider_keeps_them(): void
    {
        foreach (['database-uuids', 'database', 'file'] as $driver) {
            $this->keepFailuresIn($driver);
            foreach (range(1, 30) as $number) {
                $this->travelTo("2026-12-24 08:00:{$number}");
                $this->log($number === 7 ? 'Mail' : 'default', $number === 9 ? 'The DISK is full.' : 'Refused.');
            }

            $this->failedJobs()->index()->assertProp('records.total', 30);
            $this->assertCount(25, (array) $this->failedJobs()->index()->prop('records.data'));
            $this->assertSame(5, count((array) $this->panel()->list('failed-jobs?page=2')->prop('records.data')), $driver);
            $this->panel()->list('failed-jobs?sort=failed_at&search=mail')->assertProp('records.total', 1)->assertProp('records.data.0.queue', 'Mail');
            $found = $this->panel()->list('failed-jobs?search=disk')->assertProp('records.total', 1);
            $id = $found->prop('records.data.0.job_id');
            $this->assertIsString($id);
            $this->assertStringContainsString('The DISK is full.', (string) json_encode($this->failedJobs()->show($id)->prop('record.error')));
            $this->failedJobs()->callAction(DeleteAction::class, $id)->assertRedirect();
            $this->failedJobs()->index()->assertProp('records.total', 29);
            $this->get("/admin/failed-jobs/{$id}")->assertNotFound();
            $this->get('/admin/failed-jobs/all')->assertNotFound();
            $this->get('/admin/failed-jobs/99999999999999999999999')->assertNotFound();
        }
    }

    public function test_an_application_that_discards_its_failed_jobs_has_none(): void
    {
        $this->keepFailuresIn('null');
        $this->log('default', 'Refused.');

        $this->failedJobs()->index()->assertProp('records.total', 0);
        $this->assertSame([], $this->badges());
    }

    public function test_a_retry_queues_the_job_again_and_forgets_the_failure(): void
    {
        $id = $this->failed('grace@example.com');
        SendIssue::$isAnswering = true;

        $this->failedJobs()->callAction(RetryJob::class, $id)->assertInertiaFlash('toasts.0.title', 'The job is queued again.');

        $this->failedJobs()->index()->assertProp('records.total', 0);
        $this->work();
        $this->assertSame(['grace@example.com'], SendIssue::$sent);
    }

    public function test_a_retry_beside_another_of_the_same_job_queues_it_once(): void
    {
        $id = $this->failed();
        Cache::lock("halogen-operations.retry.{$id}", 60)->get();

        $this->failedJobs()->callAction(RetryJob::class, $id)->assertInertiaFlash('toasts.0.title', 'The job is gone: it was retried or forgotten.');

        $this->assertDatabaseCount('jobs', 0);
    }

    public function test_a_job_that_cannot_be_queued_again_stays_failed(): void
    {
        Exceptions::fake();
        $id = (string) Str::uuid();
        $this->app?->make('queue.failer')->log('gone', 'default', (string) json_encode(['uuid' => $id, 'displayName' => 'Import']), new RuntimeException('Refused.'));

        $this->failedJobs()->callAction(RetryJob::class, $id)->assertInertiaFlash('toasts.0.title', "The job wasn't queued again. The log has the error.");

        Exceptions::assertReportedCount(1);
        $this->failedJobs()->index()->assertProp('records.total', 1);
    }

    public function test_a_selection_runs_again_or_is_forgotten(): void
    {
        $ids = [$this->failed(), $this->failed(), $this->failed(), $this->failed()];

        $this->failedJobs()->callBulkAction(RetryJobs::class, [$ids[0], $ids[1]])->assertRedirect();
        $this->assertDatabaseCount('jobs', 2);
        $this->failedJobs()->index()->assertProp('records.total', 2);

        $this->failedJobs()->callBulkAction(DeleteBulkAction::class, [$ids[2], $ids[3]])->assertRedirect();
        $this->assertDatabaseCount('jobs', 2);
        $this->failedJobs()->index()->assertProp('records.total', 0);
    }

    public function test_a_batch_shows_how_far_it_has_come(): void
    {
        SendIssue::$isAnswering = true;
        $done = Bus::batch([new SendIssue])->name('Send #4')->dispatch();
        $this->work();
        // Laravel dates a batch by the system's clock, which no test moves.
        DB::table('job_batches')->update(['created_at' => time() - 60]);
        $running = Bus::batch([new SendIssue, new SendIssue, new SendIssue])->name('')->dispatch();
        $this->work(once: true);

        $this->batches()->index()->assertProp('records.total', 2)
            ->assertProp('records.data.0.id', $running->id)->assertProp('records.data.0.name', null)
            ->assertProp('records.data.0.state', 'running')->assertProp('records.data.0.progress', 33)
            ->assertProp('records.data.1.name', 'Send #4')->assertProp('records.data.1.state', 'finished')->assertProp('records.data.1.progress', 100)
            ->assertRecordActionHidden(CancelBatch::class, $done->id)
            ->assertRecordActionVisible(CancelBatch::class, $running->id)
            ->assertRecordActionHidden(RetryBatch::class, $running->id);
        $this->panel()->list('batches?search=send')->assertProp('records.total', 1);
        $this->batches()->show($running->id)->assertProp('record.total_jobs', 3)->assertHeaderActionVisible(CancelBatch::class)->assertHeaderActionHidden(RetryBatch::class);
        $this->get('/admin/batches/all')->assertNotFound();
    }

    public function test_cancelling_a_batch_skips_the_jobs_that_check_for_it(): void
    {
        SendIssue::$isAnswering = true;
        $batch = Bus::batch([new SendIssue])->dispatch();

        $this->batches()->callAction(CancelBatch::class, $batch->id)->assertInertiaFlash('toasts.0.title', 'The batch is cancelled.');
        $this->work();

        $this->assertSame([], SendIssue::$sent);
        $this->batches()->index()->assertProp('records.data.0.state', 'cancelled');
        $this->batches()->callAction(CancelBatch::class, $batch->id)->assertForbidden();
    }

    public function test_a_retry_runs_a_batchs_failed_jobs_again(): void
    {
        $batch = Bus::batch([new SendIssue, new SendIssue])->allowFailures()->dispatch();
        $this->work();
        $this->batches()->index()->assertProp('records.data.0.state', 'failing')->assertProp('records.data.0.failed_jobs', 2);
        SendIssue::$isAnswering = true;

        $this->batches()->callAction(RetryBatch::class, $batch->id)->assertInertiaFlash('toasts.0.title', "The batch's 2 failed jobs are queued again.");
        $this->work();

        $this->assertCount(2, SendIssue::$sent);
        $this->batches()->index()->assertProp('records.data.0.state', 'finished')->assertProp('records.data.0.failed_jobs', 0);
    }

    public function test_a_batch_whose_failures_are_forgotten_says_so(): void
    {
        $batch = Bus::batch([new SendIssue])->dispatch();
        $this->work();
        $this->artisan('queue:flush');

        $this->batches()->index()->assertProp('records.data.0.state', 'cancelled')->assertProp('records.data.0.failed_jobs', 1);
        $this->batches()->callAction(RetryBatch::class, $batch->id)->assertInertiaFlash('toasts.0.title', 'No failed job of the batch is kept.');
    }

    public function test_the_schedule_tells_each_tasks_health(): void
    {
        $this->travelTo('2026-12-24 08:00:30');
        $schedule = $this->app?->make(Schedule::class);
        $this->assertInstanceOf(Schedule::class, $schedule);
        foreach (['fine', 'failed', 'late', 'running'] as $name) {
            $schedule->command($name)->hourly();
        }
        Artisan::call('schedule-monitor:sync');
        $schedule->command('unsynced')->daily();
        $this->ran('fine', ['last_started_at' => now()->subMinutes(2), 'last_finished_at' => now()->subMinute()]);
        $this->ran('failed', ['last_started_at' => now()->subMinutes(2), 'last_failed_at' => now()->subMinute()]);
        $this->ran('late', ['last_started_at' => now()->subHours(3), 'last_finished_at' => now()->subHours(3)]);
        $this->ran('running', ['last_started_at' => now()->subSeconds(20), 'last_finished_at' => now()->subMinutes(59)]);

        $rows = $this->panel()->get('schedule')->prop('table.records.data');

        $this->assertIsArray($rows);
        $this->assertSame(['failed' => 'failed', 'fine' => 'healthy', 'late' => 'late', 'running' => 'running', 'unsynced' => 'not_synced'], array_column($rows, 'health', 'name'));
        $this->assertStringStartsWith('2026-12-24T09:00:00', $rows[1]['next_due_at']);
        $this->assertNull($rows[4]['next_due_at'] ?? null);
        $this->assertSame(['/admin/schedule' => ['label' => '2', 'color' => 'danger']], $this->badges());
    }

    public function test_the_gate_says_who_sees_the_work_and_who_changes_it(): void
    {
        $id = $this->failed();
        $batch = Bus::batch([new SendIssue])->dispatch();
        $this->actingAs(Member::who(sees: true, manages: false));

        $this->failedJobs()->index()->assertRecordActionHidden(RetryJob::class, $id)->assertRecordActionHidden(DeleteAction::class, $id);
        $this->failedJobs()->callAction(RetryJob::class, $id)->assertForbidden();
        $this->failedJobs()->callAction(DeleteAction::class, $id)->assertForbidden();
        $this->failedJobs()->callBulkAction(RetryJobs::class, [$id]);
        $this->failedJobs()->callBulkAction(DeleteBulkAction::class, [$id]);
        $this->batches()->callAction(CancelBatch::class, $batch->id)->assertForbidden();
        $this->batches()->callAction(RetryBatch::class, $batch->id)->assertForbidden();
        $this->failedJobs()->index()->assertProp('records.total', 1);
        $this->assertFalse(Bus::findBatch($batch->id)?->cancelled());

        $this->actingAs(Member::who(sees: false, manages: true));
        foreach (['queues', 'failed-jobs', "failed-jobs/{$id}", 'batches', "batches/{$batch->id}", 'schedule'] as $path) {
            $this->get("/admin/{$path}")->assertForbidden();
        }
        $this->failedJobs()->callAction(DeleteAction::class, $id)->assertForbidden();
    }

    public function test_horizon_leaves_the_schedule_alone(): void
    {
        $panel = fn (Operations $plugin): Panel => Panel::make('beside')->renderer(React::class)->accessFor('open-admin')->plugins([$plugin]);

        $beside = $panel(Operations::make()->horizon()->scheduleMonitor())->definition();
        $this->assertSame([[SchedulePage::class], []], [$beside->pages, $beside->resources]);
        $alone = $panel(Operations::make())->definition();
        $this->assertSame([[QueuesPage::class], [FailedJobResource::class, BatchResource::class]], [$alone->pages, $alone->resources]);
        $this->expectException(LogicException::class);
        $panel(Operations::make()->horizon());
    }

    public function test_every_text_has_its_vietnamese(): void
    {
        $texts = [];
        foreach ((array) glob(__DIR__.'/../src/*.php') as $file) {
            preg_match_all('/(?:__|trans_choice)\((\'(?:[^\'\\\\]|\\\\.)*\'|"(?:[^"\\\\]|\\\\.)*")/', (string) file_get_contents((string) $file), $found);
            $texts = [...$texts, ...array_map(fn (string $text): string => substr($text, 1, -1), $found[1])];
        }
        $texts = array_values(array_unique($texts));
        sort($texts);

        $this->assertSame($texts, array_keys((array) json_decode((string) file_get_contents(__DIR__.'/../lang/vi.json'), true)));
    }

    private function failedJobs(): ResourceTester
    {
        return $this->panel()->resource(FailedJobResource::class);
    }

    private function batches(): ResourceTester
    {
        return $this->panel()->resource(BatchResource::class);
    }

    /** The ID of a job that failed for good. */
    private function failed(string $to = 'reader@example.com'): string
    {
        $before = DB::table('failed_jobs')->pluck('uuid');
        SendIssue::dispatch($to);
        $this->work();

        return (string) DB::table('failed_jobs')->whereNotIn('uuid', $before)->sole()->uuid;
    }

    private function work(bool $once = false): void
    {
        Artisan::call('queue:work', ['--sleep' => 0, $once ? '--once' : '--stop-when-empty' => true]);
    }

    private function keepFailuresIn(string $driver): void
    {
        config(['queue.failed.driver' => $driver, 'queue.failed.path' => $path = sys_get_temp_dir().'/halogen-operations-'.getmypid().'.json']);
        @unlink($path);
        DB::table('failed_jobs')->delete();
        $this->app?->forgetInstance('queue.failer');
    }

    private function log(string $queue, string $error): void
    {
        $payload = (string) json_encode(['uuid' => $uuid = (string) Str::uuid(), 'displayName' => 'Import']);
        // The older provider writes no UUID, which today's table asks for.
        if (config('queue.failed.driver') === 'database') {
            DB::table('failed_jobs')->insert(['uuid' => $uuid, 'connection' => 'database', 'queue' => $queue, 'payload' => $payload, 'exception' => $error, 'failed_at' => now()]);
        } else {
            $this->app?->make('queue.failer')->log('database', $queue, $payload, new RuntimeException($error));
        }
    }

    /** @param array<string, mixed> $dates */
    private function ran(string $task, array $dates): void
    {
        MonitoredScheduledTask::query()->where('name', $task)->sole()->update($dates);
    }

    /** @return list<array<string, mixed>> */
    private function cards(): array
    {
        return array_values($this->panel()->widgetData(QueueSizes::class, 'queues')['stats']);
    }

    /** @return array<string, mixed> */
    private function badges(): array
    {
        $page = $this->panel()->get('queues');

        return $this->get('/admin/queues', [
            'X-Inertia' => 'true',
            'X-Inertia-Version' => $page->version,
            'X-Inertia-Partial-Component' => $page->component,
            'X-Inertia-Partial-Data' => 'navigationBadges',
        ])->json('props.navigationBadges');
    }
}
