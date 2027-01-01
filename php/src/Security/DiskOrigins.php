<?php

declare(strict_types=1);

namespace Halogen\Security;

use Illuminate\Filesystem\FilesystemAdapter;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Storage;

/**
 * The addresses that serve the files of a disk: its public URL's, and the one that signs its temporary URLs.
 *
 * @internal
 */
final class DiskOrigins
{
    private const int SECONDS = 3600;

    /**
     * @param  list<string>  $disks
     * @return list<string>
     */
    public static function of(array $disks): array
    {
        return array_values(array_unique(array_merge(...array_map(self::ofDisk(...), $disks))));
    }

    /**
     * @param  mixed  $disk  A disk's name or, inside another disk, its configuration.
     * @return list<string>
     */
    private static function ofDisk(mixed $disk): array
    {
        $config = is_string($disk) ? config("filesystems.disks.{$disk}") : $disk;
        if (! is_array($config)) {
            return [];
        }

        return match ($config['driver'] ?? null) {
            'scoped' => self::ofDisk($config['disk'] ?? null),
            'read-through' => [...self::ofDisk($config['primary'] ?? null), ...self::ofDisk($config['fallback'] ?? null)],
            // The application signs and serves the files of a local disk.
            'local' => self::origins([$config['url'] ?? null]),
            default => Cache::remember(
                'halogen.disk-origins:'.hash('sha256', (is_string($disk) ? $disk : '').json_encode($config, JSON_PARTIAL_OUTPUT_ON_ERROR)),
                self::SECONDS,
                fn (): array => self::ofBucket($config),
            ),
        };
    }

    /**
     * @param  array<mixed>  $config
     * @return list<string>
     */
    private static function ofBucket(array $config): array
    {
        // S3 signs on the machine, and only the address of what it signs counts, so no role is asked for its keys.
        if ($config['driver'] === 's3') {
            $config = [...$config, 'key' => 'halogen', 'secret' => 'halogen', 'token' => null, 'credentials' => null];
        }
        $disk = rescue(fn () => Storage::build($config));
        if (! $disk instanceof FilesystemAdapter) {
            return [];
        }

        return self::origins([
            rescue(fn (): string => $disk->url('file'), report: false),
            rescue(fn (): ?string => $disk->providesTemporaryUrls() ? $disk->temporaryUrl('file', now()->addMinute()) : null, report: false),
        ]);
    }

    /**
     * @param  list<mixed>  $urls
     * @return list<string>
     */
    private static function origins(array $urls): array
    {
        return array_values(array_unique(array_filter(array_map(Origin::of(...), $urls))));
    }
}
