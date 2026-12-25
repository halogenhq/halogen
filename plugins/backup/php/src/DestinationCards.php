<?php

declare(strict_types=1);

namespace Halogen\Backup;

use Carbon\CarbonImmutable;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Widgets\Context;
use Halogen\Widgets\EmptyState;
use Halogen\Widgets\Formatted;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;
use Spatie\Backup\Tasks\Monitor\HealthChecks\IsReachable;
use Spatie\Backup\Tasks\Monitor\HealthChecks\MaximumAgeInDays;
use Spatie\Backup\Tasks\Monitor\HealthChecks\MaximumStorageInMegabytes;

/** A card for each monitored destination, which says what is wrong with it. */
final class DestinationCards extends StatsOverviewWidget
{
    public function __construct(private readonly Destinations $destinations) {}

    public function content(Context $context): StatsOverview
    {
        return StatsOverview::make(array_values($this->destinations->all()->map($this->card(...))->all()))
            ->emptyState(EmptyState::make(__('No destination is monitored'))
                ->description(__("Monitor the backup on each disk that it's made to, in laravel-backup's settings."))
                ->icon(Icon::DatabaseBackup));
    }

    /**
     * What the disk, a check of the application's own or a run says is in the log alone.
     *
     * @return Stat<never>
     */
    private function card(Destination $destination): Stat
    {
        $failed = $this->destinations->failedAt($destination);
        [$state, $icon, $color] = match (true) {
            ! $destination->isReachable() => [__('Unreachable'), Icon::CircleX, Color::Danger],
            ! $destination->isHealthy(), $failed !== null => [__('Unhealthy'), Icon::CircleX, Color::Danger],
            default => [__('Healthy'), Icon::CircleCheck, Color::Success],
        };
        $newest = $destination->archives[0] ?? null;
        $lines = [...self::problems($destination), ...$failed === null ? [] : [__('The last run failed :failed.')]];
        if (! $destination->isReachable() || self::ownChecks($destination) > 0 || $failed !== null) {
            $lines[] = __('The log has the details.');
        }
        if ($newest !== null) {
            $lines[] = __('The newest archive was made :newest, and the archives take :size.');
        }
        $stat = Stat::make(__(':backup on :disk', ['backup' => $destination->backup, 'disk' => $destination->disk]), $state)->icon($icon)->color($color);
        if ($lines !== []) {
            $stat->description(implode(' ', $lines));
        }
        if ($failed !== null) {
            $stat->descriptionValue('failed', Formatted::since($failed));
        }

        return $newest === null ? $stat : $stat
            ->descriptionValue('newest', Formatted::since(CarbonImmutable::createFromTimestamp($newest['made_at'])))
            ->descriptionValue('size', Formatted::bytes(array_sum(array_column($destination->archives, 'size'))));
    }

    /** @return list<string> */
    private static function problems(Destination $destination): array
    {
        $problems = [];
        if (! $destination->isReachable()) {
            $problems[] = __("The disk can't be read.");
        }
        if (in_array(MaximumAgeInDays::class, $destination->failures, true)) {
            $problems[] = $destination->archives === [] ? __('The destination has no archive.') : __('The newest archive is older than the monitor allows.');
        }
        if (in_array(MaximumStorageInMegabytes::class, $destination->failures, true)) {
            $problems[] = __('The archives take more room than the monitor allows.');
        }
        $own = self::ownChecks($destination);
        if ($own > 0) {
            $problems[] = trans_choice("The destination fails one of the application's own checks.|The destination fails :count of the application's own checks.", $own);
        }

        return $problems;
    }

    private static function ownChecks(Destination $destination): int
    {
        return count(array_diff($destination->failures, [IsReachable::class, MaximumAgeInDays::class, MaximumStorageInMegabytes::class]));
    }
}
