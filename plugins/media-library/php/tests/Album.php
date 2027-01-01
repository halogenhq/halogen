<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;
use Spatie\MediaLibrary\HasMedia;
use Spatie\MediaLibrary\InteractsWithMedia;

/**
 * @property int $id
 * @property string $title
 */
#[UsePolicy(AlbumPolicy::class)]
final class Album extends Model implements HasMedia
{
    use InteractsWithMedia;

    public $timestamps = false;

    protected $guarded = [];

    public function registerMediaCollections(): void
    {
        $this->addMediaCollection('photos')->useDisk('public');
        $this->addMediaCollection('slides')->useDisk('public');
    }
}
