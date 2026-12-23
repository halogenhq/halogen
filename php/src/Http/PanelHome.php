<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\PanelDefinition;
use Halogen\Schema\Absent;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Contracts\Auth\Authenticatable;
use LogicException;

/**
 * Where `homeUrl()` or `homeUrlUsing()` leads the user, in place of a home dashboard.
 *
 * @internal
 */
final readonly class PanelHome
{
    public function __construct(private PanelDefinition $panel, private CurrentTenant $tenant) {}

    /** Null where the user has none, such as outside every tenant. */
    public function urlOf(Authenticatable $user): ?string
    {
        $home = $this->panel->serving->homeUrl;
        if ($this->panel->tenant !== null && $this->tenant->get() === null) {
            return null;
        }
        $url = $home instanceof Closure ? $home($user) : $home;

        return $url === null || SafeUrl::isWeb($url) ? $url : throw new LogicException("The [{$this->panel->id}] panel's home [{$url}] is neither a relative URL nor one whose scheme is http or https.");
    }

    public function prop(?Authenticatable $user): string|Absent|null
    {
        return match (true) {
            $this->panel->serving->homeUrl === null => Absent::Property,
            $user === null => is_string($this->panel->serving->homeUrl) && $this->panel->tenant === null ? $this->panel->serving->homeUrl : null,
            default => $this->urlOf($user),
        };
    }
}
