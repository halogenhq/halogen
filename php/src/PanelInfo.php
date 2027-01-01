<?php

declare(strict_types=1);

namespace Halogen;

use Closure;
use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Model;

/** A panel as its provider and its plugins made it. */
final class PanelInfo
{
    /** @var list<string> The tags of the languages that its pages come in, such as `en` and `pt-BR`. */
    public array $locales {
        get => $this->tags ??= ($this->readLocales)();
    }

    /** @var list<string>|null */
    private ?array $tags = null;

    /** @var Closure(): list<string> */
    private readonly Closure $readLocales;

    /**
     * @param  string  $path  Without slashes around it, and empty at the root.
     * @param  class-string<Model&Tenant>|null  $tenant
     * @param  list<class-string<Resource<*>>>  $resources
     * @param  list<class-string<PanelPage>>  $pages
     * @param  string|null  $domain  The one host that the panel answers on, or null for a panel on every host.
     * @param  string  $locale  The tag of the language that it speaks unless `localeUsing()` picks another.
     * @param  list<string>|(Closure(): list<string>)  $locales  A closure reads them once, when something asks for them.
     * @param  array<string, string>  $contentLocales  The names of the languages that its records are written in, by their tags, the main one first.
     */
    public function __construct(
        public readonly string $id,
        public readonly string $path,
        public readonly string $guard,
        public readonly ?string $tenant,
        public readonly array $resources,
        public readonly array $pages,
        public readonly ?string $domain = null,
        public readonly string $locale = 'en',
        array|Closure $locales = ['en', 'vi'],
        public readonly array $contentLocales = [],
    ) {
        $this->readLocales = is_array($locales) ? static fn (): array => $locales : $locales;
    }
}
