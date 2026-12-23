<?php

declare(strict_types=1);

namespace Halogen\I18n;

use Closure;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Http\Request;

/**
 * The languages that a panel offers its users, those of its records, and how it writes numbers.
 *
 * @internal
 */
final class LanguageSettings
{
    /** @var list<string> Those of the user menu, in order. */
    public array $offered = [];

    /** @var (Closure(Authenticatable, string): void)|null */
    public ?Closure $onChanged = null;

    public ?string $formatting = null;

    /** @var (Closure(Request): ?string)|null */
    public ?Closure $formattingUsing = null;

    /** @var array<string, string> The names of the languages that the records are written in, by their tags. */
    public array $content = [];

    /** @var class-string<TranslationDriver>|null */
    public ?string $driver = null;
}
