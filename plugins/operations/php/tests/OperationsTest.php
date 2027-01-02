<?php

declare(strict_types=1);

namespace Halogen\Operations\Tests;

use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Operations\BatchResource;
use Halogen\Operations\CancelBatch;
use Halogen\Operations\FailedJobResource;
use Halogen\Operations\FinishedJob;
use Halogen\Operations\FinishedJobResource;
use Halogen\Operations\Operations;
use Halogen\Operations\QueueSizes;
use Halogen\Operations\QueuesPage;
use Halogen\Operations\Recorder;
use Halogen\Operations\RetryBatch;
use Halogen\Operations\RetryJob;
use Halogen\Operations\RetryJobs;
use Halogen\Operations\RunKind;
use Halogen\Operations\RunOutcome;
use Halogen\Operations\ScheduledTaskResource;
use Halogen\Operations\Task;
use Halogen\Operations\TaskResource;
use Halogen\Panel;
use Halogen\PanelInfo;
use Halogen\React\React;
use Halogen\Testing\ResourceTester;
use Illuminate\Console\Scheduling\Schedule;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Exceptions;
use Illuminate\Support\Str;
use InvalidArgumentException;
use LogicException;
use RuntimeException;
use Spatie\ScheduleMonitor\Models\MonitoredScheduledTask;

final class OperationsTest extends TestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        [SendIssue::$isAnswering, SendIssue::$sent, RebuildIndex::$isAnswering] = [false, [], true];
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

        $rows = $this->panel()->list('schedule')->prop('records.data');

        $this->assertIsArray($rows);
        $this->assertSame(['failed' => 'failed', 'fine' => 'healthy', 'late' => 'late', 'running' => 'running', 'unsynced' => 'not_synced'], array_column($rows, 'health', 'name'));
        $this->assertStringStartsWith('2026-12-24T09:00:00', $rows[1]['next_due_at']);
        $this->assertNull($rows[4]['next_due_at'] ?? null);
        $this->assertSame(['/admin/schedule' => ['label' => '2', 'color' => 'danger']], $this->badges());
    }

    public function test_a_scheduled_task_lists_its_newest_runs(): void
    {
        $this->travelTo('2026-12-24 08:00:30');
        $this->app?->make(Schedule::class)->command('fine')->hourly();
        Artisan::call('schedule-monitor:sync');
        foreach ([
            ['starting', []],
            ['finished', ['runtime' => 12.34, 'exit_code' => 0, 'output' => 'token=secret']],
            ['skipped', null],
            ['starting', []],
            ['failed', ['runtime' => 192, 'exit_code' => 1, 'output' => null]],
            ['failed', ['failure_message' => 'Scheduled command [fine] failed with exit code [1].']],
        ] as [$type, $meta]) {
            MonitoredScheduledTask::query()->sole()->logItems()->create(['type' => $type, 'meta' => $meta]);
        }
        $name = MonitoredScheduledTask::query()->sole()->getAttribute('name');

        $page = $this->panel()->resource(ScheduledTaskResource::class)->show($name);

        $this->assertSame([
            ['failed', "3\u{A0}min 12\u{A0}s", 1, 'Scheduled command [fine] failed with exit code [1].'],
            ['skipped', null, null, null],
            ['succeeded', "12.3\u{A0}s", 0, null],
        ], array_map(fn (array $run): array => [$run['values']['outcome'], $run['values']['took'], $run['values']['exit_code'], $run['values']['error']], (array) $page->prop('record.runs')));
        $this->assertStringStartsWith('2026-12-24T07:57:18', $page->prop('record.runs.0.values.started_at'));
        $this->assertStringNotContainsString('secret', (string) json_encode($page->props));
        $this->get('/admin/schedule/gone')->assertNotFound();
    }

    public function test_a_job_is_kept_as_it_ends(): void
    {
        SendIssue::$isAnswering = true;
        SendIssue::dispatch('grace@example.com');
        CountView::dispatch();
        SendIssue::dispatchSync();
        $this->work();
        SendIssue::$isAnswering = false;
        $failed = $this->failed();

        $page = $this->finishedJobs()->index()
            ->assertProp('records.data.0.label', SendIssue::class)->assertProp('records.data.0.outcome', 'failed')
            ->assertProp('records.data.1.outcome', 'succeeded')->assertMissingProp('records.data.2');
        $runs = FinishedJob::query()->orderByDesc('id')->get();
        [$ofFailed, $ofSucceeded] = array_values((array) $page->prop('recordUrls'));
        $this->assertStringEndsWith("/admin/failed-jobs/{$failed}", $ofFailed);
        $this->assertNull($ofSucceeded);
        $this->assertSame([RunKind::Job, 'database', 'default', 1], [$runs[0]->kind, $runs[0]->connection, $runs[0]->queue, $runs[0]->attempts]);
        $this->assertNotNull($runs[0]->duration_ms);
        $this->assertStringNotContainsString('grace@example.com', (string) json_encode($runs));
        $this->panel()->list('finished-jobs?filter[outcome]=succeeded')->assertProp('records.data.0.outcome', 'succeeded')->assertMissingProp('records.data.1');
        $this->panel()->list('finished-jobs?search=nothing')->assertMissingProp('records.data.0');
    }

    public function test_a_job_that_runs_again_is_kept_once_it_ends(): void
    {
        $job = new SendIssue;
        $job->tries = 2;
        dispatch($job);

        $this->work(once: true);
        $this->assertDatabaseCount('halogen_operations_runs', 0);
        $this->work(once: true);
        $this->assertSame([RunOutcome::Failed, 2], [FinishedJob::query()->sole()->outcome, FinishedJob::query()->sole()->attempts]);

        SendIssue::$isAnswering = true;
        $this->artisan('queue:retry', ['id' => ['all']]);
        $this->work();
        $this->assertSame(RunOutcome::Succeeded, FinishedJob::query()->sole()->outcome);
    }

    public function test_no_finished_job_is_kept_until_the_application_asks(): void
    {
        $recorder = new Recorder;
        $recorder->serves(new PanelInfo('admin', 'admin', 'web', null, [], []), Operations::make());
        $this->app?->instance(Recorder::class, $recorder);
        SendIssue::$isAnswering = true;
        SendIssue::dispatch();
        $this->work();

        $this->assertDatabaseCount('halogen_operations_runs', 0);
    }

    public function test_a_finished_job_goes_after_its_time_and_a_tasks_run_after_a_year(): void
    {
        $this->travelTo('2026-12-24 08:00:00');
        foreach ([['a', RunKind::Job, 4], ['b', RunKind::Job, 2], ['c', RunKind::Task, 400], ['d', RunKind::Task, 300]] as [$id, $kind, $days]) {
            $this->ranFor($id, $kind, ['outcome' => RunOutcome::Succeeded, 'finished_at' => now()->subDays($days)]);
        }

        $this->assertSame(0, Artisan::call('halogen:prune'));

        $this->assertSame(['b', 'd'], FinishedJob::query()->orderBy('run_id')->pluck('run_id')->all());
    }

    public function test_the_shorter_time_of_two_panels_holds(): void
    {
        $recorder = new Recorder;
        foreach (['admin' => 10, 'desk' => 2, 'archive' => 30] as $panel => $days) {
            $recorder->serves(new PanelInfo($panel, $panel, 'web', null, [], []), Operations::make()->finishedJobs()->finishedJobsRetention($days));
        }
        $this->ranFor('a', RunKind::Job, ['outcome' => RunOutcome::Succeeded, 'finished_at' => now()->subDays(3)]);
        $this->ranFor('b', RunKind::Job, ['outcome' => RunOutcome::Succeeded, 'finished_at' => now()->subDay()]);

        $recorder->prune();

        $this->assertSame('b', FinishedJob::query()->sole()->run_id);
    }

    public function test_a_task_runs_on_its_queue_and_keeps_its_runs(): void
    {
        $this->actingAs(Member::hire('Bao', manages: false));
        $this->tasks()->callAction(RebuildIndex::class, 'rebuild-index')->assertForbidden();
        $this->actingAs(Member::hire('Ada', manages: true));
        $this->tasks()->index()->assertProp('records.data.0.label', 'Rebuild the index')->assertProp('records.data.0.outcome', null)
            ->assertProp('records.data.1.label', 'Send reminders')
            ->assertRecordActionVisible(RebuildIndex::class, 'rebuild-index')->assertRecordActionHidden(RebuildIndex::class, 'send-reminders');
        $this->tasks()->callAction(RebuildIndex::class, 'send-reminders')->assertForbidden();
        $this->assertDatabaseCount('jobs', 0);

        $this->tasks()->callAction(RebuildIndex::class, 'rebuild-index')->assertRedirect();
        $this->workOn('search');
        $this->tasks()->index()->assertProp('records.data.0.outcome', 'running')->assertProp('records.data.0.started_by', 'Ada');
        $this->work();

        $this->tasks()->index()->assertProp('records.data.0.outcome', 'succeeded')->assertProp('records.data.1.outcome', null);
        $this->tasks()->show('rebuild-index')->assertProp('record.runs.0.values.outcome', 'succeeded')->assertProp('record.runs.0.values.started_by', 'Ada')->assertMissingProp('record.runs.1');
        $this->finishedJobs()->index()->assertProp('records.data.0.label', 'Rebuild the index')->assertMissingProp('records.data.1');
        $ada = (string) Member::query()->where('name', 'Ada')->sole()->getKey();
        $this->panel()->list("finished-jobs?filter[user_id]={$ada}")->assertProp('filters.2.options', [$ada => 'Ada'])->assertProp('records.data.0.label', 'Rebuild the index');
        $this->panel()->list('finished-jobs?filter[user_id]=99')->assertMissingProp('records.data.0');

        RebuildIndex::$isAnswering = false;
        Exceptions::fake();
        $this->tasks()->callAction(RebuildIndex::class, 'rebuild-index')->assertRedirect();
        $this->workOn('search');
        $this->work();
        $this->tasks()->index()->assertProp('records.data.0.outcome', 'failed');
        $this->get('/admin/operations-tasks/gone')->assertNotFound();
    }

    public function test_a_task_that_queues_its_work_reads_queued(): void
    {
        $ada = Member::hire('Ada', manages: true);
        $this->actingAs($ada);
        SendIssue::$isAnswering = true;

        $this->tasks()->callAction(SendReminders::class, 'send-reminders')->assertRedirect();
        $this->work();

        $run = FinishedJob::query()->where('kind', RunKind::Task)->sole();
        $this->assertSame([RunOutcome::Queued, 'admin', (string) $ada->getKey()], [$run->outcome, $run->panel, $run->user_id]);
        $this->assertSame(SendIssue::class, FinishedJob::query()->where('kind', RunKind::Job)->sole()->name);
    }

    public function test_a_run_that_never_ends_is_a_failed_one_after_a_day(): void
    {
        $this->ranFor('lost', RunKind::Task, ['outcome' => RunOutcome::Running, 'started_at' => now()]);
        $this->tasks()->index()->assertProp('records.data.0.outcome', 'running')->assertProp('records.data.0.started_by', '7');
        $this->travel(25)->hours();

        $this->tasks()->index()->assertProp('records.data.0.outcome', 'failed');
        $this->assertSame(0, Artisan::call('halogen:prune'));

        $run = FinishedJob::query()->sole();
        $this->assertSame(RunOutcome::Failed, $run->outcome);
        $this->assertNotNull($run->finished_at);
    }

    public function test_a_task_of_the_request_and_a_retention_that_keeps_nothing_are_refused(): void
    {
        try {
            Task::of(CountReaders::class);
            $this->fail('A task that runs in the request passed.');
        } catch (LogicException $refusal) {
            $this->assertStringContainsString('add queued() or queue()', $refusal->getMessage());
        }
        $this->expectException(InvalidArgumentException::class);
        Operations::make()->finishedJobsRetention(days: 0);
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
        foreach (['queues', 'failed-jobs', "failed-jobs/{$id}", 'finished-jobs', 'batches', "batches/{$batch->id}", 'schedule', 'operations-tasks', 'operations-tasks/rebuild-index'] as $path) {
            $this->get("/admin/{$path}")->assertForbidden();
        }
        $this->failedJobs()->callAction(DeleteAction::class, $id)->assertForbidden();
    }

    public function test_horizon_leaves_the_schedule_alone(): void
    {
        $panel = fn (Operations $plugin): Panel => Panel::make('beside')->renderer(React::class)->accessFor('open-admin')->plugins([$plugin]);

        $beside = $panel(Operations::make()->horizon()->scheduleMonitor())->definition();
        $this->assertSame([[], [ScheduledTaskResource::class]], [$beside->pages, $beside->resources]);
        $this->assertSame([FinishedJobResource::class], $panel(Operations::make()->horizon()->finishedJobs())->definition()->resources);
        $alone = $panel(Operations::make())->definition();
        $this->assertSame([[QueuesPage::class], [FailedJobResource::class, BatchResource::class]], [$alone->pages, $alone->resources]);
        $this->expectException(LogicException::class);
        $panel(Operations::make()->horizon());
    }

    private function failedJobs(): ResourceTester
    {
        return $this->panel()->resource(FailedJobResource::class);
    }

    private function finishedJobs(): ResourceTester
    {
        return $this->panel()->resource(FinishedJobResource::class);
    }

    private function tasks(): ResourceTester
    {
        return $this->panel()->resource(TaskResource::class);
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

    private function workOn(string $queue): void
    {
        Artisan::call('queue:work', ['--sleep' => 0, '--queue' => $queue, '--stop-when-empty' => true]);
    }

    /** @param array<string, mixed> $values */
    private function ranFor(string $id, RunKind $kind, array $values): void
    {
        FinishedJob::query()->create(['run_id' => $id, 'kind' => $kind, 'name' => 'rebuild-index', 'label' => 'Rebuild the index', 'panel' => 'admin', 'user_id' => '7', ...$values]);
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
