<?php

declare(strict_types=1);

namespace Halogen\I18n;

use Closure;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Http\Request;
use InvalidArgumentException;

/**
 * What a panel's builder says of its languages.
 *
 * @internal
 */
trait SetsLanguages
{
    private readonly LanguageSettings $languages;

    /**
     * The languages that the user menu offers, in order, the panel's own among them. The browser keeps the choice, which
     * the panel follows unless it has a `localeUsing()`. That one reads it with {@see ChosenLocale::of()}.
     *
     * @param  list<string>  $locales  Such as `['vi', 'en']`.
     */
    public function locales(array $locales): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->languages->offered = array_map(fn (string $locale): string => self::languageTag(__FUNCTION__, $locale), $locales);

        return $this;
    }

    /**
     * Keeps the language that a logged-in user chooses, such as in their row, where `localeUsing()` finds it.
     *
     * @template TUser of Authenticatable
     *
     * @param  Closure(TUser, string): void  $save
     */
    public function onLocaleChanged(Closure $save): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->languages->onChanged = $save;

        return $this;
    }

    /** How the panel writes numbers, amounts and dates, such as `es-ES`. As its language does, unless set. */
    public function formattingLocale(string $locale): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->languages->formatting = self::languageTag(__FUNCTION__, $locale);

        return $this;
    }

    /**
     * How each request writes them, as in `fn (Request $request) => $request->user()?->number_format`. Null, and what is no
     * language tag, give the panel's.
     *
     * @param  Closure(Request): ?string  $locale
     */
    public function formattingLocaleUsing(Closure $locale): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->languages->formattingUsing = $locale;

        return $this;
    }

    /**
     * Adds a language that the records are written in, whose value each `translatable()` field takes. The first is the main
     * one.
     *
     * @param  string  $name  What the switcher calls it, in English, which the `lang` files may translate.
     */
    public function contentLocale(string $locale, string $name): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $tag = self::languageTag(__FUNCTION__, $locale);
        if (isset($this->languages->content[$tag]) || trim($name) === '') {
            throw new InvalidArgumentException("contentLocale(): the language [{$tag}] is ".(trim($name) === '' ? 'without a name.' : 'there twice.'));
        }
        $this->languages->content[$tag] = $name;

        return $this;
    }

    /** @param class-string<TranslationDriver> $driver Reads and writes the values of the `translatable()` fields. */
    public function translationDriver(string $driver): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->languages->driver = $driver;

        return $this;
    }

    private static function languageTag(string $setter, string $locale): string
    {
        $tag = Catalogs::tag($locale);

        return FormattingLocale::isTag($tag) ? $tag : throw new InvalidArgumentException("{$setter}(): [{$locale}] is no language tag, such as `en` or `pt-BR`.");
    }
}
