<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Model;

/** A panel as its provider and its plugins made it. */
final readonly class PanelInfo
{
    /**
     * @param  string  $path  Without slashes around it, and empty at the root.
     * @param  class-string<Model&Tenant>|null  $tenant
     * @param  list<class-string<Resource<*>>>  $resources
     * @param  list<class-string<PanelPage>>  $pages
     * @param  string|null  $domain  The one host that the panel answers on, or null for a panel on every host.
     * @param  string  $locale  The one that the panel speaks unless `localeUsing()` picks another.
     * @param  list<string>  $locales  The tags of those that its pages come in, such as `en` and `pt-BR`.
     */
    public function __construct(
        public string $id,
        public string $path,
        public string $guard,
        public ?string $tenant,
        public array $resources,
        public array $pages,
        public ?string $domain = null,
        public string $locale = 'en',
        public array $locales = ['en', 'vi'],
    ) {}
}
