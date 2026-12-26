<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use RuntimeException;
use Spatie\MediaLibrary\HasMedia;
use Spatie\MediaLibrary\InteractsWithMedia;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

/**
 * @property int $id
 * @property string $title
 */
#[UsePolicy(MeetupPolicy::class)]
final class Meetup extends Model implements HasMedia
{
    use InteractsWithMedia;

    public $timestamps = false;

    protected $guarded = [];

    /** Whether the conversion of a photo fails. */
    public static bool $isBroken = false;

    public function registerMediaCollections(): void
    {
        $this->addMediaCollection('photos')->useDisk('public')->acceptsMimeTypes(['image/jpeg', 'image/png']);
        $this->addMediaCollection('cover')->useDisk('public')->singleFile();
        $this->addMediaCollection('papers')->useDisk('vault');
    }

    public function registerMediaConversions(?Media $media = null): void
    {
        if (self::$isBroken) {
            throw new RuntimeException('The darkroom is dark.');
        }
        $this->addMediaConversion('thumb')->nonQueued()->performOnCollections('photos', 'papers')->width(20);
    }
}
