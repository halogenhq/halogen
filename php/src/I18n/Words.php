<?php

declare(strict_types=1);

namespace Halogen\I18n;

use Halogen\Http\Catalog;
use Halogen\Support\Name;
use Illuminate\Support\Facades\Lang;

/**
 * What the panel calls a column or a model that has no label of its own, in the request's language.
 *
 * @internal
 */
final class Words
{
    /**
     * What the panel's translations or the application's `lang/{locale}/validation.php` call the attribute, or else its
     * name in words, which the `lang` files may translate.
     */
    public static function column(string $name): string
    {
        $key = "validation.attributes.{$name}";
        $catalog = Catalog::current();
        $locale = app()->getLocale();
        $isSpoken = Catalogs::language($locale) === Catalogs::language($catalog->locale);
        $word = ($isSpoken ? $catalog->find($key) : null) ?? self::line($key, $locale);

        if ($word !== null) {
            return mb_ucfirst($word);
        }
        $words = mb_ucfirst($catalog->find($key) ?? self::line($key, app()->getFallbackLocale()) ?? (new Name($name))->label());
        $text = self::text($words);

        // Laravel's own messages name an attribute by its lowercase words.
        return mb_ucfirst($text === $words ? self::text(mb_strtolower($words)) : $text);
    }

    /** The text as the `lang` files translate it. */
    public static function text(string $english): string
    {
        // Only a key holds a dot. For any other text Laravel would look for a `lang` file of its name, in each locale.
        if (! str_contains($english, '.')) {
            return app(Catalogs::class)->text($english);
        }
        // `auth` is a file of Laravel's own, and no text.
        $line = Lang::get($english);

        return is_string($line) ? $line : $english;
    }

    /** The plural of a label that a host gives. Halogen knows the plurals of English alone, so another language keeps the label. */
    public static function plural(string $label): string
    {
        return self::isEnglish() ? Name::plural($label) : $label;
    }

    /** A label that a host gives, as a heading. Only English writes each word with a capital. */
    public static function title(string $label): string
    {
        return self::isEnglish() ? Name::capitalized($label) : mb_ucfirst($label);
    }

    private static function isEnglish(): bool
    {
        return Catalogs::language(app()->getLocale()) === 'en';
    }

    private static function line(string $key, string $locale): ?string
    {
        $line = Lang::hasForLocale($key, $locale) ? Lang::get($key, locale: $locale) : null;

        return is_string($line) && $line !== '' ? $line : null;
    }
}
