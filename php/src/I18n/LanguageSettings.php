<?php

declare(strict_types=1);

namespace Halogen\I18n;

use Closure;
use Illuminate\Http\Request;

/**
 * The language and the time zone of a panel's pages, the languages of its records, and how it writes numbers.
 *
 * @internal
 */
final class LanguageSettings
{
    public ?string $locale = null;

    /** @var (Closure(Request): ?string)|null */
    public ?Closure $localeUsing = null;

    /** @var array<string, string> The path of each language's messages. */
    public array $translations = [];

    public ?string $timezone = null;

    /** @var (Closure(Request): ?string)|null */
    public ?Closure $timezoneUsing = null;

    /** @var list<string> Those of the user menu, in order. */
    public array $offered = [];

    public ?Closure $onChanged = null;

    public ?string $formatting = null;

    /** @var (Closure(Request): ?string)|null */
    public ?Closure $formattingUsing = null;

    /** @var array<string, string> The names of the languages that the records are written in, by their tags. */
    public array $content = [];

    /** @var class-string<TranslationDriver>|null */
    public ?string $driver = null;
}
