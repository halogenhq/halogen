<?php

declare(strict_types=1);

namespace Halogen\Health;

use Halogen\Cluster;
use Halogen\Panel;
use Halogen\Plugin;

/**
 * Shows the checks that the application registers with laravel-health on a page of the panel, with a summary on its home
 * dashboard. The application's gate says who sees them, as `viewHealth`, and who runs them, as `runHealthChecks`.
 */
final class Health implements Plugin
{
    /** @var class-string<Cluster>|null */
    public private(set) ?string $cluster = null;

    public private(set) ?string $navigationGroup = null;

    public static function make(): self
    {
        return new self;
    }

    /** @param class-string<Cluster> $cluster Holds the page. */
    public function cluster(string $cluster): self
    {
        $this->cluster = $cluster;

        return $this;
    }

    public function navigationGroup(string $label): self
    {
        $this->navigationGroup = $label;

        return $this;
    }

    public function id(): string
    {
        return 'health';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel
            ->pages([HealthPage::class])
            ->widgets([HealthSummary::make()->visibleFor('viewHealth')]);
    }
}
