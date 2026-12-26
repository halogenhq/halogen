<?php

declare(strict_types=1);

namespace Database\Seeders;

use App\Enums\SubscriberStatus;
use App\Jobs\SendIssueEmail;
use App\Models\Issue;
use App\Models\Subscriber;
use Illuminate\Database\Seeder;
use Illuminate\Queue\CallQueuedHandler;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\DB;

/**
 * The queue's work as its tables keep it: a reader's email of #6, which its job refused yesterday morning since #6 is still a
 * draft, the batch of #4's send, and that of an export of the subscribers that is going on.
 */
final class OperationsSeeder extends Seeder
{
    use SeedsRecords;

    private const string FAILED_JOB = '019b2f6a-5e10-7c3a-9a41-6f2d0c8e1a01';

    public function run(): void
    {
        $forge = $this->publication('forge');
        $draft = Issue::query()->whereBelongsTo($forge)->where('number', 6)->firstOrFail();
        $reader = Subscriber::query()->whereBelongsTo($forge)->where('status', SubscriberStatus::Subscribed)->oldest('id')->firstOrFail();
        DB::table('failed_jobs')->insert([
            'uuid' => self::FAILED_JOB,
            'connection' => 'database',
            'queue' => 'default',
            'payload' => json_encode([
                'uuid' => self::FAILED_JOB,
                'displayName' => SendIssueEmail::class,
                'job' => CallQueuedHandler::class.'@call',
                'maxTries' => null,
                'maxExceptions' => null,
                'failOnTimeout' => false,
                'backoff' => null,
                'timeout' => null,
                'retryUntil' => null,
                'data' => ['commandName' => SendIssueEmail::class, 'command' => serialize(new SendIssueEmail($draft->id, $reader->id))],
            ], JSON_THROW_ON_ERROR),
            'exception' => "LogicException: Issue #6 hasn't been sent, so it goes to no reader.",
            'failed_at' => $this->at(-1, 7, 2),
        ]);
        $this->batch('019b2f6a-5e10-7c3a-9a41-6f2d0c8e1a02', 'Send #4', 1, 0, $this->at(-28, 1), $this->at(-28, 1, 3));
        $this->batch('019b2f6a-5e10-7c3a-9a41-6f2d0c8e1a04', 'Export subscribers', 5, 3, $this->at(-1, 23, 40));
    }

    private function batch(string $id, string $name, int $jobs, int $pending, Carbon $created, ?Carbon $finished = null): void
    {
        DB::table('job_batches')->insert([
            'id' => $id,
            'name' => $name,
            'total_jobs' => $jobs,
            'pending_jobs' => $pending,
            'failed_jobs' => 0,
            'failed_job_ids' => '[]',
            'options' => serialize([]),
            'created_at' => $created->getTimestamp(),
            'finished_at' => $finished?->getTimestamp(),
        ]);
    }
}
