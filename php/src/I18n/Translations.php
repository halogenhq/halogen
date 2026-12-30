<?php

declare(strict_types=1);

namespace Halogen\I18n;

use Closure;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Form\Field;
use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Halogen\Schema\ContentLocale;
use Halogen\Schema\FormLocales;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Context;
use LogicException;

/**
 * The languages that the panel's records are written in, and their values.
 *
 * @internal
 */
final readonly class Translations
{
    private const string LIST = 'halogen.list_locale';

    /** @var array<string, string> The names of the languages, by their tags. */
    public array $names;

    /** @param array<string, string> $names */
    private function __construct(array $names, private ?TranslationDriver $driver)
    {
        $this->names = $names;
    }

    public static function current(): self
    {
        return self::of(app()->bound(PanelDefinition::class) ? app(PanelDefinition::class) : null);
    }

    public static function of(?PanelDefinition $panel): self
    {
        $settings = $panel?->languages;
        $driver = $settings?->driver === null ? null : app($settings->driver);
        // The boot check names a driver that isn't one.
        $driver = $driver instanceof TranslationDriver ? $driver : null;

        return new self(array_map(Words::text(...), $settings->content ?? []), $driver);
    }

    /** @return list<string> */
    public function locales(): array
    {
        return array_map(strval(...), array_keys($this->names));
    }

    /** The one that a condition reads, and that a required field asks for. */
    public function first(): ?string
    {
        return $this->locales()[0] ?? null;
    }

    /** The one that a page starts in: the user's own, another of its language, or the first. */
    public function active(): ?string
    {
        $locale = Catalog::current()->locale;
        $language = fn (string $tag): string => strtolower(strtok($tag, '-') ?: $tag);

        return array_find($this->locales(), fn (string $one): bool => strcasecmp($one, $locale) === 0)
            ?? array_find($this->locales(), fn (string $one): bool => $language($one) === $language($locale))
            ?? $this->first();
    }

    /**
     * Runs work that reads the list whose query string is given, in the language that the list shows.
     *
     * @template TResult
     *
     * @param  Closure(): TResult  $work
     * @return TResult
     */
    public static function ofList(string $query, Closure $work): mixed
    {
        parse_str($query, $asked);

        /** @var TResult */
        return Context::scope($work, hidden: [self::LIST => $asked['locale'] ?? '']);
    }

    /** The one that a page shows: that which its `?locale=` names, or else the one that it starts in. */
    public function shown(mixed $asked = null): ?string
    {
        $asked ??= Context::getHidden(self::LIST) ?? request()->query->all()['locale'] ?? null;

        return (is_string($asked) ? array_find($this->locales(), fn (string $one): bool => strcasecmp($one, $asked) === 0) : null) ?? $this->active();
    }

    /** @return list<string> Those that a search looks in. */
    public function searched(string $shown): array
    {
        $fallback = $this->driver?->fallbackLocale();

        return array_values(array_unique([$shown, ...($fallback !== null && isset($this->names[$fallback]) ? [$fallback] : [])]));
    }

    public function toSchema(): ?FormLocales
    {
        $active = $this->active();

        return $active === null ? null : new FormLocales(array_map(fn (string $code): ContentLocale => new ContentLocale($code, $this->names[$code]), $this->locales()), $active);
    }

    /** The value in the language that the page shows, or in the one that it falls back to. */
    public function text(Model $record, string $column): ?Translation
    {
        $shown = $this->shown();

        return $shown === null || in_array($column, $record->getHidden(), true) ? null : $this->filled($this->driver()->getTranslation($record, $column, $shown, true));
    }

    /**
     * What `text()` gives of a record that holds the values, by their languages, in the column.
     *
     * @param  array<mixed>  $values
     */
    public function textAmong(array $values, Model $record, string $column): ?string
    {
        if ($values === $this->all($record, $column)) {
            return $this->text($record, $column)?->value;
        }

        return array_find(
            array_map(fn (?string $locale): mixed => $values[$locale ?? ''] ?? null, [$this->shown(), $this->driver()->fallbackLocale()]),
            fn (mixed $value): bool => is_string($value) && trim($value) !== '',
        );
    }

    public function in(Model $record, string $column, string $locale): ?string
    {
        return in_array($column, $record->getHidden(), true) ? null : $this->filled($this->driver()->getTranslation($record, $column, $locale, false))?->value;
    }

    /** @return array<string, string> The value in each of the panel's languages that has one. */
    public function all(Model $record, string $column): array
    {
        $values = [];
        foreach ($this->locales() as $locale) {
            $values[$locale] = $this->in($record, $column, $locale);
        }

        return array_filter($values, is_string(...));
    }

    public function translates(Model $record, string $column): bool
    {
        return $this->driver?->isTranslatable($record, $column) ?? false;
    }

    /** Whether what a column or an entry shows is a related record's translated one. */
    public function translatesRelated(mixed $source): bool
    {
        return $source instanceof RelatedColumn && $this->translates($source->holder(), $source->name());
    }

    /**
     * Writes the values of the translatable fields that differ from the record's, and removes the blank ones. A language
     * that the values leave out keeps its own.
     *
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     * @return array<string, mixed> Those of the other fields.
     */
    public function write(Model $record, array $fields, array $values): array
    {
        foreach ($fields as $field) {
            $name = $field->name();
            $sent = $values[$name] ?? null;
            if (! $field->isTranslatable() || ! array_key_exists($name, $values) || $sent !== null && ! is_array($sent)) {
                continue;
            }
            unset($values[$name]);
            foreach (array_intersect_key($sent ?? [], $this->names) as $locale => $value) {
                $held = $this->driver()->getTranslation($record, $name, $locale, false)?->value;
                if (! is_string($value) || trim($value) === '') {
                    if ($held !== null) {
                        $this->driver()->forgetTranslation($record, $name, $locale);
                    }
                } elseif ($value !== $held) {
                    $this->driver()->setTranslation($record, $name, $locale, $value);
                }
            }
        }

        return $values;
    }

    private function filled(?Translation $found): ?Translation
    {
        return $found === null || trim($found->value) === '' ? null : $found;
    }

    private function driver(): TranslationDriver
    {
        return $this->driver ?? throw new LogicException('A `translatable()` value needs the panel\'s translationDriver().');
    }
}
