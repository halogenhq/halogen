<?php

declare(strict_types=1);

namespace Halogen\I18n;

use Closure;
use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Halogen\Support\JsonFiles;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Contracts\Translation\Loader;
use Illuminate\Support\Str;
use LogicException;

/**
 * The messages that a panel shows in each language: Halogen's, those that the application's `lang` files translate, and
 * the panel's own over both.
 *
 * @internal
 */
#[Scoped]
final class Catalogs
{
    // What a panel calls its columns and its events, which Halogen can't know.
    private const string OPEN = '/^(validation\.attributes|activity\.event)\../';

    /** @var array<string, Catalog> */
    private array $catalogs = [];

    /** @var array<string, Catalog> Halogen's English, for the languages of a panel that have no messages. */
    private array $unspoken = [];

    /** @var array<string, array<string, string>> */
    private array $lines = [];

    /** @var (Closure(string): void)|null */
    private ?Closure $onMissing = null;

    public function __construct(private readonly Application $app) {}

    /** The text as the application's file of the request's language has it, or else as it is. */
    public function text(string $english): string
    {
        $line = $this->lines($this->app->getLocale())[$english] ?? null;
        if ($line === null && $this->onMissing !== null) {
            ($this->onMissing)($english);
        }

        return $line ?? $english;
    }

    /** @param (Closure(string): void)|null $record */
    public function onMissing(?Closure $record): void
    {
        $this->onMissing = $record;
    }

    public function current(): Catalog
    {
        return $this->of($this->app->bound(PanelDefinition::class) ? $this->app->make(PanelDefinition::class) : null, $this->app->getLocale());
    }

    /** The one of a locale, or English where nothing translates Halogen's messages. */
    public function of(?PanelDefinition $panel, string $locale): Catalog
    {
        [$tag, $language] = [self::tag($locale), self::language($locale)];

        $catalog = $this->find($panel, $tag) ?? $this->find($panel, $language);
        if ($catalog !== null) {
            return $catalog;
        }
        $english = $this->find($panel, 'en') ?? throw new LogicException('Halogen has no messages in English.');

        return $panel === null || ! in_array($tag, self::named($panel), true)
            ? $english
            : $this->unspoken["{$panel->id} {$tag}"] ??= new Catalog($tag, static fn (): string => json_encode($english->messages, JSON_THROW_ON_ERROR | JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES));
    }

    /** @return array<string, Catalog> Each that a page of the panel may name, by its locale. */
    public function all(PanelDefinition $panel): array
    {
        $files = [...self::files(), ...(glob($this->app->langPath('*.json')) ?: [])];
        $locales = [...array_map(fn (string $file): string => basename($file, '.json'), $files), ...array_keys($panel->languages->translations), ...$panel->languages->offered, $panel->languages->locale ?? config()->string('app.locale')];
        $catalogs = [];
        foreach ($locales as $locale) {
            $catalog = $this->of($panel, $locale);
            $catalogs[$catalog->locale] = $catalog;
        }

        return $catalogs;
    }

    public function find(?PanelDefinition $panel, string $tag): ?Catalog
    {
        if (preg_match('/^[A-Za-z0-9]+(-[A-Za-z0-9]+)*$/D', $tag) !== 1) {
            return null;
        }
        $id = "{$panel?->id} {$tag}";
        $catalog = $this->catalogs[$id] ?? $this->read($panel, $tag);
        if ($catalog !== null) {
            $this->catalogs[$id] = $catalog;
        }

        return $catalog;
    }

    /**
     * The locale that has words in the panel or in the application, as its files spell it: the one asked for, or its
     * language. One that the panel names needs none.
     */
    public function negotiate(PanelDefinition $panel, string $asked): ?string
    {
        if (! self::isLocale($asked)) {
            return null;
        }

        return array_find(
            [$asked, str_replace('-', '_', $asked), self::tag($asked), self::language($asked)],
            fn (string $locale): bool => is_dir($this->app->langPath($locale)) || $this->find($panel, self::tag($locale)) !== null || $this->lines($locale) !== [],
        ) ?? array_find([self::tag($asked), self::language($asked)], fn (string $tag): bool => in_array($tag, self::named($panel), true));
    }

    /** @return list<string> */
    public function problems(PanelDefinition $panel): array
    {
        $problems = [];
        $known = self::decode(self::path('en'));
        foreach (array_keys($panel->languages->translations) as $locale) {
            $unknown = array_filter(array_keys($this->own($panel, $locale)), fn (string $key): bool => ! isset($known[$key]) && preg_match(self::OPEN, $key) !== 1 && ! self::isForm($key, $known));
            if ($unknown !== []) {
                $problems[] = "The [{$panel->id}] panel's translations in [{$locale}] name messages that Halogen doesn't have: ".implode(', ', $unknown).'. Correct or remove them.';
            }
        }
        if ($panel->languages->locale !== null && ! self::isLocale($panel->languages->locale)) {
            $problems[] = "The [{$panel->id}] panel's locale [{$panel->languages->locale}] is no language tag, such as `en` or `pt-BR`.";
        }
        $own = self::tag($panel->languages->locale ?? config()->string('app.locale'));
        if ($panel->languages->offered !== [] && ! in_array($own, $panel->languages->offered, true)) {
            $problems[] = "The [{$panel->id}] panel's locales() leave out its own language [{$own}]. Add it there too.";
        }

        return $problems;
    }

    /** @return list<string> Why each language of the panel that has no messages reads in English. */
    public function unspoken(PanelDefinition $panel): array
    {
        $tags = array_unique([self::tag($panel->languages->locale ?? config()->string('app.locale')), ...$panel->languages->offered]);
        sort($tags);
        $unspoken = array_filter($tags, fn (string $tag): bool => $this->find($panel, $tag) === null && $this->find($panel, self::language($tag)) === null);

        return array_values(array_map(function (string $tag): string {
            $file = str_replace('-', '_', $tag);

            return "The panel's locale [{$tag}] has no messages: add them to `lang/{$file}.json` with `halogen:lang {$file}`, or with `translations('{$tag}', ...)`.";
        }, $unspoken));
    }

    /** @return list<string> Each translation of Halogen's messages that lost a placeholder of the English, whose value the user then doesn't see. */
    public function misfilled(PanelDefinition $panel): array
    {
        $catalogs = $this->all($panel);
        $english = $catalogs['en']->messages;
        $found = [];
        foreach ($catalogs as $catalog) {
            foreach ($catalog->locale === 'en' ? [] : $catalog->messages as $key => $message) {
                $text = $english[$key] ?? $english[Str::beforeLast($key, '.').'.other'] ?? null;
                if ($text === null || $text === $message) {
                    continue;
                }
                // A validation message may begin with its `:Attribute`, as Laravel's do.
                $named = self::placeholders(str_starts_with($key, 'validation.') ? Str::lower($message) : $message);
                // "One reply" says its count.
                $spelled = self::isForm($key, $english) && preg_match('/\.(zero|one|two)$/D', $key) === 1 ? [':count'] : [];
                $lost = array_diff(self::placeholders($text), $named, $spelled);
                if ($lost !== []) {
                    $found[] = "The [{$catalog->locale}] translation of \"{$text}\" lacks `".implode('`, `', $lost)."`: \"{$message}\".";
                }
            }
        }
        sort($found);

        return array_values(array_unique($found));
    }

    /** @return list<string> */
    private static function placeholders(string $message): array
    {
        preg_match_all('/:\w+/', $message, $found);

        return array_values(array_unique($found[0]));
    }

    /** @return list<string> The languages that the panel itself names. */
    private static function named(PanelDefinition $panel): array
    {
        return [...$panel->languages->offered, ...($panel->languages->locale === null ? [] : [self::tag($panel->languages->locale)])];
    }

    /** @return list<string> Those of the languages that Halogen speaks. */
    public static function files(): array
    {
        return glob(self::path('*')) ?: [];
    }

    public static function isLocale(string $given): bool
    {
        return preg_match('/^[A-Za-z]{2,8}([-_][A-Za-z0-9]{1,8})*$/D', $given) === 1;
    }

    /** Whether Halogen speaks the language, so that nothing of it is left to translate. */
    public static function ships(string $locale): bool
    {
        return is_file(self::path(self::tag($locale))) || is_file(self::path(self::language($locale)));
    }

    /** @return list<string> Halogen's messages, by which a language file of the application translates them. */
    public function english(): array
    {
        return array_values(array_unique(self::decode(self::path('en'))));
    }

    /**
     * The community's translations into a language, or into the one without its region, of the texts that the application
     * shows, and who has reviewed them.
     *
     * @return array{array<string, string>, list<string>}
     */
    public function community(string $locale): array
    {
        $directory = dirname(self::path('en')).'/community';
        $path = self::file($directory, $locale) ?? self::file($directory, self::language($locale));
        if ($path === null) {
            return [[], []];
        }
        /** @var array<string, string|array<string, string>> $community */
        $community = app(JsonFiles::class)->read($path);
        /** @var array<string, list<string>> $reviewers */
        $reviewers = app(JsonFiles::class)->read("{$directory}/reviewers.json");
        $english = self::decode(self::path('en'));
        // A plugin's file in Vietnamese has each of its texts, so one that none has is of a plugin that isn't there.
        $translations = array_filter(array_intersect_key($community, $this->lines('vi')), is_string(...));
        foreach ($english as $key => $text) {
            // The community gives a plural's forms by the English of its `other`.
            $isOne = str_ends_with($key, '.one');
            $translation = $community[$isOne ? $english[substr($key, 0, -3).'other'] : $text] ?? null;
            if (is_array($translation)) {
                $translation = $translation[$isOne ? 'one' : 'other'] ?? $translation['other'];
            }
            if ($translation !== null) {
                $translations[$text] = $translation;
            }
        }

        return [$translations, $reviewers[basename($path, '.json')] ?? []];
    }

    /** The language's file in a directory, as the directory spells it, such as `pt_BR.json` for `pt-br`. */
    public static function file(string $directory, string $locale): ?string
    {
        return array_find(glob("{$directory}/*.json") ?: [], fn (string $file): bool => strcasecmp(self::tag(basename($file, '.json')), self::tag($locale)) === 0);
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
            return new Catalog($tag, static fn (): string => (string) file_get_contents($path));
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
        $spoken = $own + $translated;
        // A language that has no `one` never falls back to English's.
        $english = array_filter($english, fn (string $key): bool => ! self::isForm($key, $spoken), ARRAY_FILTER_USE_KEY);
        $renamed = array_filter($this->own($panel, 'en'), fn (string $key): bool => preg_match(self::OPEN, $key) !== 1, ARRAY_FILTER_USE_KEY);

        return new Catalog($tag, static fn (): string => json_encode($spoken + $renamed + $english, JSON_THROW_ON_ERROR | JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES));
    }

    /** @return array<string, string> */
    private function own(?PanelDefinition $panel, string $tag): array
    {
        $path = $panel->languages->translations[$tag] ?? null;

        return $path === null ? [] : self::decode($path);
    }

    /** @return array<string, string> What the application's `lang/{locale}.json` calls each English text. */
    public function lines(string $locale): array
    {
        if (! isset($this->lines[$locale])) {
            /** @var Loader $loader */
            $loader = $this->app->make('translation.loader');
            /** @var array<string, string> $lines */
            $lines = array_filter($loader->load($locale, '*', '*'), fn (mixed $line): bool => is_string($line) && $line !== '');
            $this->lines[$locale] = $lines;
        }

        return $this->lines[$locale];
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
        /** @var array<string, string> */
        return is_file($path) ? app(JsonFiles::class)->read($path) : throw new LogicException("The translations [{$path}] don't exist.");
    }
}
