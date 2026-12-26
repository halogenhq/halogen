<?php

declare(strict_types=1);

namespace Halogen;

use Closure;

/**
 * What `Panel::resourcesUsing()` took, and from whom.
 *
 * @internal
 */
final readonly class ResourcesUsing
{
    /**
     * @param  Closure(\Halogen\Resource<*>, ResourceAdditions): mixed  $add
     * @param  string|null  $plugin  The ID of the plugin that gave it, or null for the application.
     */
    public function __construct(public Closure $add, public ?string $plugin) {}
}
