<?php

declare(strict_types=1);

namespace Halogen\Mcp;

use DateTimeInterface;
use Halogen\Ai\Program;
use Halogen\Ai\Server;
use Halogen\Ai\Tools\Seals;
use Halogen\Ai\Tools\ShownComponents;
use Halogen\Ai\Tools\ToolReply;
use Halogen\Records\StartedRuns;
use Halogen\Runs\ActionRun;
use Halogen\Runs\ProgramRuns;
use Halogen\Runs\UserRuns;
use Halogen\Schema\Absent;
use Halogen\Schema\RunState;
use Illuminate\Bus\Batch;
use Illuminate\Support\Facades\Date;
use Laravel\Mcp\Enums\ErrorCode;
use Laravel\Mcp\Exceptions\JsonRpcException;
use Laravel\Mcp\Transport\JsonRpcRequest;
use Symfony\Component\HttpKernel\Exception\NotFoundHttpException;

/**
 * The queued runs that a client follows as tasks. A task's ID is sealed, so that no other caller has it.
 *
 * @internal
 */
final readonly class Tasks
{
    private const int INTERVAL_MS = 5000;

    public function __construct(private Program $program, private Seals $seals, private StartedRuns $started, private ProgramRuns $runs) {}

    /** @return array<string, mixed> */
    public function start(string $run, string $label): array
    {
        $now = Date::now();

        return ['resultType' => 'task', ...self::task($this->seals->seal('task', ['run' => $run, 'action' => $label], ActionRun::LIFETIME), 'working', $now)];
    }

    /**
     * One that ended reports each record's outcome.
     *
     * @return array<string, mixed>
     *
     * @throws JsonRpcException
     */
    public function get(JsonRpcRequest $request): array
    {
        [$id, $run, $label, $batch] = $this->find($request);
        try {
            $status = $this->started->status($this->program, Server::Mcp, $run);
        } catch (NotFoundHttpException) {
            throw self::unknown($request);
        }
        $task = self::task($id, match ($status->status) {
            RunState::Cancelled => 'cancelled',
            RunState::Queued => 'working',
            default => 'completed',
        }, $batch->createdAt);

        return match ($task['status']) {
            'working' => [...$task, 'statusMessage' => "{$status->progress}% of the jobs ran."],
            'completed' => [...$task, 'result' => ['resultType' => 'complete', ...ToolAnswer::of(ToolReply::of("the end of the queued run of {$label}", [
                'action' => $label,
                'records' => $status->records instanceof Absent ? [] : array_map(ShownComponents::cut(...), $status->records),
                'jobs' => [
                    'total' => $batch->totalJobs,
                    'processed' => $batch->processedJobs(),
                    'failed' => $batch->failedJobs,
                    'progress' => (int) min(100, floor(UserRuns::progress($batch) * 100)),
                ],
            ]))]],
            default => $task,
        };
    }

    /**
     * Stops the jobs that wait.
     *
     * @throws JsonRpcException
     */
    public function cancel(JsonRpcRequest $request): void
    {
        $batch = $this->find($request)[3];
        if (! UserRuns::isOver($batch)) {
            $batch->cancel();
        }
    }

    /**
     * @return array{string, string, string, Batch}
     *
     * @throws JsonRpcException
     */
    private function find(JsonRpcRequest $request): array
    {
        if (! ClientCapabilities::of($request)->followsTasks()) {
            throw new JsonRpcException('The client declares no tasks.', ErrorCode::MISSING_REQUIRED_CLIENT_CAPABILITY->value, $request->id, ['requiredCapabilities' => ['extensions' => [McpServer::TASKS => (object) []]]]);
        }
        $id = $request->get('taskId');
        if (! is_string($id) || $id === '') {
            throw new JsonRpcException('Name the task in taskId.', ErrorCode::INVALID_PARAMS->value, $request->id);
        }
        ['run' => $run, 'action' => $label] = $this->seals->open('task', $id) ?? throw self::unknown($request);
        $batch = is_string($run) ? $this->runs->batch($run) : null;

        return is_string($run) && is_string($label) && $batch !== null ? [$id, $run, $label, $batch] : throw self::unknown($request);
    }

    /** @return array<string, mixed> */
    private static function task(string $id, string $status, DateTimeInterface $since): array
    {
        return [
            'taskId' => $id,
            'status' => $status,
            'createdAt' => Date::instance($since)->toJSON(),
            'lastUpdatedAt' => Date::now()->toJSON(),
            'ttlMs' => ActionRun::LIFETIME * 1000,
            'pollIntervalMs' => self::INTERVAL_MS,
        ];
    }

    private static function unknown(JsonRpcRequest $request): JsonRpcException
    {
        return new JsonRpcException('Task not found.', ErrorCode::INVALID_PARAMS->value, $request->id);
    }
}
