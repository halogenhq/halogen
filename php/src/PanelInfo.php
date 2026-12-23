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
     */
    public function __construct(
        public string $id,
        public string $path,
        public string $guard,
        public ?string $tenant,
        public array $resources,
        public array $pages,
    ) {}
}
