<?php

declare(strict_types=1);

namespace Halogen\Health;

use Illuminate\Support\Str;
use Spatie\Health\ResultStores\StoredCheckResults\StoredCheckResult;

/**
 * What a check's card says. A check that laravel-health builds in gets the plugin's words, which the reader's language has,
 * and another keeps its own.
 */
final class CheckWords
{
    /** A built-in check's name, while it keeps the name and the label that laravel-health gives it. */
    public static function label(string $name, string $label): string
    {
        $isDefault = $label === ($name === 'FlareErrorOccurrenceCount' ? 'Flare error count' : self::title($name));

        $builtIn = $isDefault ? self::builtInLabel($name) : null;

        return $builtIn === null ? $label : __($builtIn);
    }

    /** What the check measured, such as 3 ms, or else its status in words. */
    public static function summary(StoredCheckResult $check): string
    {
        // The history keeps the status, as "Ok", for a check that sets no summary.
        if ($check->shortSummary === '' || $check->shortSummary === self::title($check->status) || $check->status === 'crashed') {
            return self::verdict($check->status);
        }
        $meta = $check->meta;

        return match (true) {
            self::measured($check, 'DatabaseConnectionCount', 'connection_count') => trans_choice(':count connection|:count connections', $meta['connection_count']),
            $check->name === 'DatabaseTableSize' && $check->shortSummary === 'Table sizes are ok' => self::verdict($check->status),
            self::measured($check, 'DebugMode', 'actual') => $meta['actual'] ? __('On') : __('Off'),
            self::measured($check, 'FlareErrorOccurrenceCount', 'count') => trans_choice(':count error|:count errors', $meta['count']),
            self::measured($check, 'RedisMemoryUsage', 'memory_usage') => __(':size MB used', ['size' => $meta['memory_usage']]),
            $check->name === 'Horizon' => match ($check->shortSummary) {
                'Not running' => __('Not running'),
                'Paused' => __('Paused'),
                'Running' => __('Running'),
                default => $check->shortSummary,
            },
            default => $check->shortSummary,
        };
    }

    /** What the check found, with the numbers that it measured. */
    public static function message(StoredCheckResult $check): ?string
    {
        $message = (string) $check->notificationMessage;
        // laravel-health reports the error of a check that crashed.
        $words = $message === '' && $check->status === 'crashed' ? 'The log has the error.' : self::fixedMessage($check->name, $message);
        if ($words !== null) {
            return __($words);
        }
        [$words, $values] = $message === '' ? [null, []] : self::measuredMessage($check) ?? [null, []];
        if ($words !== null) {
            return __($words, $values);
        }

        return $message === '' ? null : $message;
    }

    /** What a check says in the same words whatever it measured. The rest of some is an error, which may tell more than the page should. */
    private static function fixedMessage(string $check, string $message): ?string
    {
        return match ($check) {
            'Backups' => match ($message) {
                'No backups found' => 'No backups found.',
                'Not enough backups found' => 'Not enough backups found.',
                'Too many backups found' => 'Too many backups found.',
                'The youngest backup was too old' => 'The newest backup is too old.',
                'The oldest backup was too young' => 'The oldest backup is too recent.',
                'Backups are not large enough' => 'No backup is large enough.',
                default => null,
            },
            'Cache' => Str::startsWith($message, ['Could not set or retrieve an application cache value', 'An exception occurred with the application cache'])
                ? "Couldn't write, read and remove a cache value."
                : null,
            'Database' => str_starts_with($message, 'Could not connect to the database') ? "Couldn't connect to the database." : null,
            'Horizon' => match ($message) {
                'Horizon does not seem to be installed correctly.' => "Horizon isn't installed correctly.",
                'Horizon is not running.' => "Horizon isn't running.",
                'Horizon is running, but the status is paused.' => 'Horizon is paused.',
                default => null,
            },
            'OptimizedApp' => match ($message) {
                'Configs are not cached.' => "The configuration isn't cached.",
                'Routes are not cached.' => "The routes aren't cached.",
                'The events are not cached.' => "The events aren't cached.",
                default => null,
            },
            'Queue' => str_starts_with($message, 'Queue jobs running failed') ? "The queue's jobs haven't run recently." : null,
            'Redis' => Str::startsWith($message, ['An exception occurred when connecting to Redis', 'Redis returned a falsy response'])
                ? "Couldn't connect to Redis."
                : null,
            'Schedule' => Str::startsWith($message, ['The schedule did not run yet', 'The last run of the schedule was']) ? "The schedule hasn't run recently." : null,
            default => null,
        };
    }

    /** @return array{string, array<string, mixed>}|null The words, and the numbers that they hold. */
    private static function measuredMessage(StoredCheckResult $check): ?array
    {
        $meta = $check->meta;

        return match (true) {
            self::measured($check, 'DatabaseConnectionCount', 'connection_count') => ['Too many database connections (:count).', ['count' => $meta['connection_count']]],
            self::measured($check, 'DatabaseSize', 'database_size') => ['The database is too large (:size GB).', ['size' => $meta['database_size']]],
            $check->name === 'DatabaseTableSize' && Str::startsWith((string) $check->notificationMessage, ['This table is too big', 'These tables are too big']) => ['These tables are too large: :tables.', [
                'tables' => collect($meta)->filter(fn (array $table): bool => $table['actualSize'] > $table['maxSize'])->pluck('name')->join(', '),
            ]],
            self::measured($check, 'DebugMode', 'actual') => $meta['actual'] ? ['Debug mode is on, and should be off.', []] : ['Debug mode is off, and should be on.', []],
            self::measured($check, 'Environment', 'actual', 'expected') => ['The environment is :actual, and should be :expected.', ['actual' => $meta['actual'], 'expected' => $meta['expected']]],
            self::measured($check, 'FlareErrorOccurrenceCount', 'count') => ['Too many errors on Flare (:count).', ['count' => $meta['count']]],
            self::measured($check, 'RedisMemoryUsage', 'memory_usage') => ['Redis uses :size MB of memory.', ['size' => $meta['memory_usage']]],
            self::measured($check, 'UsedDiskSpace', 'disk_space_used_percentage') => ['The disk is almost full (:percentage% used).', ['percentage' => $meta['disk_space_used_percentage']]],
            default => null,
        };
    }

    // A check of the application's own may have the name of a built-in one.
    private static function measured(StoredCheckResult $check, string $name, string ...$keys): bool
    {
        return $check->name === $name && array_all($keys, fn (string $key): bool => isset($check->meta[$key]));
    }

    private static function builtInLabel(string $name): ?string
    {
        return match ($name) {
            'Backups' => 'Backups',
            'Cache' => 'Cache',
            'Database' => 'Database',
            'DatabaseConnectionCount' => 'Database connections',
            'DatabaseSize' => 'Database size',
            'DatabaseTableSize' => 'Table sizes',
            'DebugMode' => 'Debug mode',
            'Environment' => 'Environment',
            'FlareErrorOccurrenceCount' => 'Flare errors',
            'OptimizedApp' => 'App optimization',
            'Queue' => 'Queue',
            'RedisMemoryUsage' => 'Redis memory',
            'Schedule' => 'Schedule',
            'UsedDiskSpace' => 'Disk space used',
            default => null,
        };
    }

    private static function verdict(string $status): string
    {
        return match ($status) {
            'ok' => __('Healthy'),
            'warning' => __('Warning'),
            'crashed' => __("Didn't finish"),
            'skipped' => __('Skipped'),
            default => __('Failing'),
        };
    }

    // As laravel-health words a name or a status.
    private static function title(string $name): string
    {
        return Str::of($name)->snake()->replace('_', ' ')->title()->value();
    }
}
