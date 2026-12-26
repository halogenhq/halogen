<?php

declare(strict_types=1);

namespace Database\Seeders;

use Illuminate\Database\Seeder;
use Illuminate\Support\Str;
use Spatie\Health\Enums\Status;
use Spatie\Health\Models\HealthCheckResultHistoryItem;

/** The checks' last three mornings. The disk ran low on the second, until someone cleared the old workbooks. */
final class HealthSeeder extends Seeder
{
    use SeedsRecords;

    public function run(): void
    {
        foreach ([-3 => 64, -2 => 83, -1 => 41] as $days => $used) {
            $isLow = $used > 70;
            $at = $this->at($days, 5);
            $batch = (string) Str::uuid();
            foreach ([
                ['check_name' => 'Database', 'check_label' => 'Database'],
                ['check_name' => 'Cache', 'check_label' => 'Cache'],
                [
                    'check_name' => 'UsedDiskSpace',
                    'check_label' => 'Used Disk Space',
                    'status' => $isLow ? Status::warning() : Status::ok(),
                    'short_summary' => "{$used}%",
                    'notification_message' => $isLow ? "The disk is almost full ({$used}% used)." : '',
                    'meta' => ['disk_space_used_percentage' => $used],
                ],
            ] as $result) {
                HealthCheckResultHistoryItem::query()->forceCreate([
                    'status' => Status::ok(),
                    'short_summary' => 'Ok',
                    'notification_message' => '',
                    'meta' => [],
                    ...$result,
                    'batch' => $batch,
                    'ended_at' => $at,
                    'created_at' => $at,
                    'updated_at' => $at,
                ]);
            }
        }
    }
}
