<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Carbon\CarbonImmutable;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Widgets\Context;
use Halogen\Widgets\EmptyState;
use Halogen\Widgets\Formatted;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;
use Illuminate\Contracts\Cache\Repository as Cache;
use Illuminate\Contracts\Config\Repository as Config;
use Illuminate\Contracts\Queue\Factory;
use Illuminate\Support\Str;
use Throwable;

/** A card for the default connection's own queue, and for each that the plugin's `queues()` names. */
final class QueueSizes extends StatsOverviewWidget
{
    // These run a job in the process that dispatches it, or drop it.
    private const array KEEP_NO_JOBS = ['sync', 'deferred', 'background', 'null'];

    public function __construct(
        private readonly Operations $plugin,
        private readonly Factory $queues,
        private readonly Config $config,
        private readonly Cache $cache,
    ) {}

    public function content(Context $context): StatsOverview
    {
        return StatsOverview::make(array_map(fn (array $queue): Stat => $this->card(...$queue), $this->watched()))
            ->emptyState(EmptyState::make(__('No queue keeps its jobs'))
                ->description(__("The default connection runs a job as it's dispatched, or discards it."))
                ->icon(Icon::Layers));
    }

    /** @return list<array{string, string}> Each queue's connection and name. */
    private function watched(): array
    {
        $default = $this->config->string('queue.default');
        $queues = in_array($this->config->get("queue.connections.{$default}.driver") ?? 'null', self::KEEP_NO_JOBS, true)
            ? []
            : [[$default, (string) $this->config->get("queue.connections.{$default}.queue", 'default')]];
        foreach ($this->plugin->queues as $named) {
            $queues[] = str_contains($named, ':') ? [Str::before($named, ':'), Str::after($named, ':')] : [$default, $named];
        }

        return array_values(array_unique($queues, SORT_REGULAR));
    }

    /** @return Stat<never> */
    private function card(string $connection, string $name): Stat
    {
        $label = __(':queue on :connection', ['queue' => $name, 'connection' => $connection]);
        try {
            $queue = $this->queues->connection($connection);
            [$pending, $delayed, $running, $oldest] = [$queue->pendingSize($name), $queue->delayedSize($name), $queue->reservedSize($name), $queue->creationTimeOfOldestPendingJob($name)];
        } catch (Throwable $error) {
            $this->reportHourly($connection, $name, $error);

            // One connection that doesn't answer leaves the others their cards.
            return Stat::make($label, __('No answer'))
                ->description(__("The connection can't be read. The log has the error."))
                ->icon(Icon::CircleX)
                ->color(Color::Danger);
        }
        $counts = ['delayed' => $delayed, 'running' => $running];
        $description = $this->config->get("queue.connections.{$connection}.driver") === 'sqs'
            ? __('Estimated. Delayed: :delayed. Running: :running.', $counts)
            : __('Delayed: :delayed. Running: :running.', $counts);
        $card = Stat::make($label, $pending)->icon(Icon::Layers);

        return $oldest === null
            ? $card->description($description)
            : $card->description($description.' '.__('The oldest was queued :oldest.'))->descriptionValue('oldest', Formatted::since(CarbonImmutable::createFromTimestamp($oldest)));
    }

    /** Each tab polls the page, so a connection that stays down is reported once an hour. A cache that is down too reports each time. */
    private function reportHourly(string $connection, string $name, Throwable $error): void
    {
        if (rescue(fn (): bool => $this->cache->add("halogen-operations.unread.{$connection}.{$name}", true, 3600), true, report: false)) {
            report($error);
        }
    }
}
