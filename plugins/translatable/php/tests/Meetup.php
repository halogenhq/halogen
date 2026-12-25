<?php

declare(strict_types=1);

namespace Halogen\Translatable\Tests;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Casts\Attribute;
use Illuminate\Database\Eloquent\Model;
use Spatie\Translatable\Attributes\Translatable;
use Spatie\Translatable\HasTranslations;

/**
 * @property int $id
 * @property string $title
 * @property string|null $notes
 * @property string $city
 */
#[UsePolicy(MeetupPolicy::class)]
#[Translatable('title', 'notes')]
final class Meetup extends Model
{
    use HasTranslations;

    public $timestamps = false;

    protected $guarded = [];

    /** A meetup in Hanoi falls back to its Vietnamese title. */
    public function getFallbackLocale(): ?string
    {
        return $this->city === 'Hanoi' ? 'vi' : null;
    }

    /**
     * Spaces typed twice are one, and the city shows beside the title.
     *
     * @return Attribute<string, string>
     */
    protected function title(): Attribute
    {
        return Attribute::make(
            get: fn (?string $value): string => blank($value) ? '' : "{$value} ({$this->city})",
            set: fn (string $value): string => (string) preg_replace('/\s+/', ' ', $value),
        );
    }
}
