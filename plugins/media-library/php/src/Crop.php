<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Spatie\MediaLibrary\MediaCollections\Models\Media;

/**
 * The part of an image that its conversions show, in pixels of the original. Spatie keeps it as the media's manipulation of
 * every conversion.
 *
 * @internal
 */
final readonly class Crop
{
    // Those of Spatie's image package: width, height, x and y.
    private const string MANIPULATION = 'manualCrop';

    private const string EVERY_CONVERSION = '*';

    private const int MOST_PIXELS = 1_000_000;

    private function __construct(public int $x, public int $y, public int $width, public int $height) {}

    /** Null for what is no crop. */
    public static function from(mixed $value): ?self
    {
        $pixels = is_array($value) ? [$value['x'] ?? null, $value['y'] ?? null, $value['width'] ?? null, $value['height'] ?? null] : [];
        [$x, $y, $width, $height] = [...$pixels, null, null, null, null];

        return is_int($x) && is_int($y) && is_int($width) && is_int($height) && min($x, $y) >= 0 && min($width, $height) >= 1 && max($x, $y, $width, $height) <= self::MOST_PIXELS
            ? new self($x, $y, $width, $height)
            : null;
    }

    public static function of(Media $media): ?self
    {
        [$width, $height, $x, $y] = [...array_values($media->manipulations[self::EVERY_CONVERSION][self::MANIPULATION] ?? []), null, null, null, null];

        return self::from(['x' => $x, 'y' => $y, 'width' => $width, 'height' => $height]);
    }

    /**
     * The media's manipulations with this crop, and with none for null.
     *
     * @param  array<array<mixed>>  $manipulations
     * @return array<array<mixed>>
     */
    public static function into(array $manipulations, ?self $crop): array
    {
        $every = $manipulations[self::EVERY_CONVERSION] ?? [];
        unset($manipulations[self::EVERY_CONVERSION], $every[self::MANIPULATION]);
        if ($crop !== null) {
            $every[self::MANIPULATION] = [$crop->width, $crop->height, $crop->x, $crop->y];
        }

        return $every === [] ? $manipulations : [...$manipulations, self::EVERY_CONVERSION => $every];
    }

    /** @return array{x: int, y: int, width: int, height: int} */
    public function toArray(): array
    {
        return ['x' => $this->x, 'y' => $this->y, 'width' => $this->width, 'height' => $this->height];
    }
}
