<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Halogen\HasColor;
use Halogen\HasLabel;
use Halogen\Schema\Color;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

/** What a media's MIME type says that it is. */
enum MediaKind: string implements HasColor, HasLabel
{
    case Image = 'image';
    case Video = 'video';
    case Audio = 'audio';
    case Document = 'document';
    case Other = 'other';

    public static function of(Media $media): self
    {
        return array_find(self::cases(), fn (self $kind): bool => Str::startsWith((string) $media->mime_type, $kind->prefixes())) ?? self::Other;
    }

    public function label(): string
    {
        return match ($this) {
            self::Image => __('Image'),
            self::Video => __('Video'),
            self::Audio => __('Audio'),
            self::Document => __('Document'),
            self::Other => __('Other'),
        };
    }

    public function color(): Color
    {
        return match ($this) {
            self::Image => Color::Success,
            self::Video => Color::Info,
            self::Audio => Color::Warning,
            self::Document => Color::Primary,
            self::Other => Color::Gray,
        };
    }

    /** @param Builder<covariant Model> $media */
    public function narrow(Builder $media): void
    {
        $prefixes = $this === self::Other ? array_merge(...array_map(fn (self $kind): array => $kind->prefixes(), self::cases())) : $this->prefixes();
        $media->where(function (Builder $query) use ($prefixes): void {
            foreach ($prefixes as $prefix) {
                $this === self::Other ? $query->whereNotLike('mime_type', "{$prefix}%") : $query->orWhereLike('mime_type', "{$prefix}%");
            }
            if ($this === self::Other) {
                $query->orWhereNull('mime_type');
            }
        });
    }

    /** @return list<string> */
    private function prefixes(): array
    {
        return match ($this) {
            self::Image => ['image/'],
            self::Video => ['video/'],
            self::Audio => ['audio/'],
            self::Document => ['application/pdf', 'text/', 'application/msword', 'application/vnd.', 'application/rtf'],
            self::Other => [],
        };
    }
}
