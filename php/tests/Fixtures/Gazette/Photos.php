<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Gazette;

use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\Check;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Storage;
use Illuminate\Validation\ValidationException;

/**
 * The names of the photos that the article holds, and the tokens of those that a save adds.
 *
 * @extends RelatedValue<Article, list<string>>
 */
final class Photos extends RelatedValue
{
    /** Whether a save fails once it has stored its files. */
    public static bool $fails = false;

    public function cast(): string
    {
        return 'array';
    }

    public function load(Collection $records): iterable
    {
        return Extra::of($records, 'photo');
    }

    public function check(?Model $record, mixed $value, Check $check): void
    {
        $held = $record === null ? [] : Extra::of(new Collection([$record]), 'photo')[$record->id] ?? [];
        foreach ($value as $index => $photo) {
            if (! in_array($photo, $held, true) && $check->upload($photo) === null) {
                throw ValidationException::withMessages(["{$check->field}.{$index}" => 'This is no photo.']);
            }
        }
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $held = Extra::of(new Collection([$record]), 'photo')[$record->id] ?? [];
        $photos = [];
        foreach ($value as $photo) {
            if (in_array($photo, $held, true)) {
                $photos[] = $photo;

                continue;
            }
            $upload = $save->upload($photo);
            Storage::disk('public')->putFileAs('photos', $upload->file(), $upload->name);
            $save->onRollback(fn () => Storage::disk('public')->delete("photos/{$upload->name}"));
            $photos[] = $upload->name;
        }
        Extra::put($record, 'photo', $photos);
        if (self::$fails) {
            throw ValidationException::withMessages([$save->field => 'The darkroom is dark.']);
        }

        return $held === $photos ? null : new Change($held, $photos);
    }
}
