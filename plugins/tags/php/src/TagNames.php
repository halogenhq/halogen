<?php

declare(strict_types=1);

namespace Halogen\Tags;

use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Spatie\Tags\Tag;

/** @internal */
final class TagNames
{
    /** @return class-string<Tag> The one that `config/tags.php` names. */
    public static function model(): string
    {
        $model = config('tags.tag_model');

        return is_string($model) && is_a($model, Tag::class, true) ? $model : Tag::class;
    }

    public static function stored(?string $type): ?string
    {
        return app(TagsPlugin::class)->stored($type);
    }

    /** In the reader's language, or in the first that has a name. */
    public static function of(Tag $tag): string
    {
        $names = array_filter($tag->getTranslations('name'), fn (mixed $name): bool => is_string($name) && $name !== '');

        return $names[$tag::getLocale()] ?? array_values($names)[0] ?? '';
    }

    /**
     * Keeps the tags whose name in the reader's language holds the text. Spatie's `containing()` takes `%` and `_` for more
     * than themselves. The engine lowers the text too, since SQLite's `lower()` leaves the letters beyond ASCII as they are.
     *
     * @param  Builder<covariant Model>  $tags
     */
    public static function search(Builder $tags, string $text): void
    {
        $name = $tags->getQuery()->getGrammar()->wrap('name->'.self::model()::getLocale());
        // @phpstan-ignore argument.type (The grammar quotes the name.)
        $tags->whereRaw("lower({$name}) like lower(?) escape '!'", ['%'.strtr($text, ['!' => '!!', '%' => '!%', '_' => '!_']).'%']);
    }
}
