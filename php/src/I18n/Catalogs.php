<?php

declare(strict_types=1);

namespace Halogen\I18n;

use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Illuminate\Container\Attributes\Singleton;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Contracts\Translation\Loader;
use LogicException;

/**
 * The messages that a panel shows in each language: Halogen's, those that the application's `lang` files translate, and
 * the panel's own over both.
 *
 * @internal
 */
#[Singleton]
final class Catalogs
{
    // What a panel calls its columns and its events, which Halogen can't know.
    private const string OPEN = '/^(validation\.attributes|activity\.event)\../';

    /** @var array<string, Catalog> */
    private array $catalogs = [];

    public function __construct(private readonly Application $app) {}

    public function current(): Catalog
    {
        return $this->of($this->app->bound(PanelDefinition::class) ? $this->app->make(PanelDefinition::class) : null, $this->app->getLocale());
    }

    /** The one of a locale, or English where nothing translates Halogen's messages. */
    public function of(?PanelDefinition $panel, string $locale): Catalog
    {
        [$tag, $language] = [self::tag($locale), self::language($locale)];

        return $this->find($panel, $tag) ?? $this->find($panel, $language) ?? $this->find($panel, 'en') ?? throw new LogicException('Halogen has no messages in English.');
    }

    public function find(?PanelDefinition $panel, string $tag): ?Catalog
    {
        if (preg_match('/^[A-Za-z0-9]+(-[A-Za-z0-9]+)*$/D', $tag) !== 1) {
            return null;
        }
        $id = "{$panel?->id} {$tag}";
        $catalog = $this->catalogs[$id] ?? $this->read($panel, $tag);
        // A visitor may ask for any tag, and a long-lived worker keeps what is here.
        if ($catalog !== null) {
            $this->catalogs[$id] = $catalog;
        }

        return $catalog;
    }

    /** The locale that has words in the panel or in the application, as its files spell it: the one asked for, or its language. */
    public function negotiate(PanelDefinition $panel, string $asked): ?string
    {
        return preg_match('/^[A-Za-z]{2,8}([-_][A-Za-z0-9]{1,8})*$/D', $asked) !== 1 ? null : array_find(
            [$asked, str_replace('-', '_', $asked), self::tag($asked), self::language($asked)],
            fn (string $locale): bool => is_dir($this->app->langPath($locale)) || $this->find($panel, self::tag($locale)) !== null || $this->lines($locale) !== [],
        );
    }

    /** @return list<string> */
    public function problems(PanelDefinition $panel): array
    {
        $problems = [];
        $known = self::decode(self::path('en'));
        foreach (array_keys($panel->translations) as $locale) {
            $unknown = array_filter(array_keys($this->own($panel, $locale)), fn (string $key): bool => ! isset($known[$key]) && preg_match(self::OPEN, $key) !== 1 && ! self::isForm($key, $known));
            if ($unknown !== []) {
                $problems[] = "The [{$panel->id}] panel's translations in [{$locale}] name messages that Halogen doesn't have: ".implode(', ', $unknown).'.';
            }
        }
        if ($panel->locale !== null && $this->find($panel, self::tag($panel->locale)) === null && $this->find($panel, self::language($panel->locale)) === null) {
            $problems[] = "The [{$panel->id}] panel's locale [{$panel->locale}] has no messages: translate Halogen's in `lang/{$panel->locale}.json`, or give them with `translations()`.";
        }
        $own = self::tag($panel->locale ?? config()->string('app.locale'));
        if ($panel->languages->offered !== [] && ! in_array($own, $panel->languages->offered, true)) {
            $problems[] = "The [{$panel->id}] panel's locales() leave out its own language [{$own}].";
        }
        foreach ($panel->languages->offered as $locale) {
            if ($this->find($panel, $locale) === null && $this->find($panel, self::language($locale)) === null) {
                $problems[] = "The [{$panel->id}] panel offers the language [{$locale}], which has no messages: translate Halogen's in `lang/{$locale}.json`, or give them with `translations()`.";
            }
        }

        return $problems;
    }

    public static function tag(string $locale): string
    {
        return str_replace('_', '-', $locale);
    }

    public static function language(string $locale): string
    {
        return explode('-', self::tag($locale))[0];
    }

    private function read(?PanelDefinition $panel, string $tag): ?Catalog
    {
        $path = self::path($tag);
        $own = $this->own($panel, $tag);
        if (is_file($path) && $own === [] && ($tag === 'en' || $this->own($panel, 'en') === [])) {
            return new Catalog($tag, fn (): string => (string) file_get_contents($path));
        }
        $lines = $this->lines($tag) ?: $this->lines(str_replace('-', '_', $tag));
        $language = self::language($tag);
        if ($language !== $tag) {
            if (! is_file($path) && $own === [] && $lines === []) {
                return null;
            }
            $own += $this->own($panel, $language);
        }
        $shipped = array_find([$path, self::path($language)], fn (string $file): bool => is_file($file));
        $english = self::decode(self::path('en'));
        $translated = $shipped === null ? array_filter(array_map(fn (string $text): string => $lines[$text] ?? '', $english)) : self::decode($shipped);
        if ($shipped === null && $translated === [] && $own === []) {
            return null;
        }
        // A language that has no `one` never falls back to English's.
        $english = array_filter($english, fn (string $key): bool => ! self::isForm($key, $own + $translated), ARRAY_FILTER_USE_KEY);
        $renamed = array_filter($this->own($panel, 'en'), fn (string $key): bool => preg_match(self::OPEN, $key) !== 1, ARRAY_FILTER_USE_KEY);

        return new Catalog($tag, fn (): string => json_encode($own + $translated + $renamed + $english, JSON_THROW_ON_ERROR | JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES));
    }

    /** @return array<string, string> */
    private function own(?PanelDefinition $panel, string $tag): array
    {
        $path = $panel->translations[$tag] ?? null;

        return $path === null ? [] : self::decode($path);
    }

    /** @return array<string, string> What the application's `lang/{locale}.json` calls each English text. */
    private function lines(string $locale): array
    {
        /** @var Loader $loader */
        $loader = $this->app->make('translation.loader');

        /** @var array<string, string> */
        return array_filter($loader->load($locale, '*', '*'), fn (mixed $line): bool => is_string($line) && $line !== '');
    }

    /**
     * Whether the key is a plural form of a message that has others, such as `few`.
     *
     * @param  array<string, string>  $known
     */
    private static function isForm(string $key, array $known): bool
    {
        return preg_match('/^(.+)\.(zero|one|two|few|many)$/D', $key, $parts) === 1 && isset($known["{$parts[1]}.other"]);
    }

    private static function path(string $tag): string
    {
        return dirname(__DIR__, 2)."/resources/lang/{$tag}.json";
    }

    /** @return array<string, string> */
    private static function decode(string $path): array
    {
        $json = is_file($path) ? file_get_contents($path) : throw new LogicException("The translations [{$path}] don't exist.");

        /** @var array<string, string> */
        return json_decode((string) $json, true, flags: JSON_THROW_ON_ERROR);
    }
}
