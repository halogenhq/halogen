<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\Cluster;
use Halogen\Eloquent\Column;
use Halogen\Panel;
use Halogen\PanelInfo;
use Halogen\Plugin;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * Shows the feature flags that the application defines with Laravel Pennant, whom each is on for, and turns them on and off.
 * The application's gate says who sees them, as `viewFeatureFlags`, and who changes them, as `manageFeatureFlags`.
 */
final class FeatureFlags implements Plugin
{
    /** @var class-string<Cluster>|null */
    public private(set) ?string $cluster = null;

    public private(set) ?string $navigationGroup = null;

    /** @var list<Column<Model, *>> */
    public private(set) array $scopes = [];

    /** @var list<class-string<\Halogen\Resource<*>>> */
    private array $resources = [];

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

    /** Files the page in another group of the sidebar than Operations. */
    public function navigationGroup(string $label): self
    {
        $this->navigationGroup = $label;

        return $this;
    }

    /**
     * Turns flags on and off for a record of the column's model, which the user finds by the column. Call it once for each
     * model that the application checks flags for. The panel needs a resource of the model.
     *
     * @param  Column<Model, *>  $column
     */
    public function featureScope(Column $column): self
    {
        $this->scopes[] = $column;

        return $this;
    }

    public function id(): string
    {
        return 'feature-flags';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->resources([FlagResource::class, StoredValueResource::class])
            ->onBoot(function (PanelInfo $info): void {
                $this->resources = $info->resources;
                foreach ($this->scopes as $column) {
                    $this->resourceOf($column->model());
                }
            });
    }

    /**
     * @internal
     *
     * @param  class-string<Model>  $model
     * @return \Halogen\Resource<Model>
     */
    public function resourceOf(string $model): Resource
    {
        foreach ($this->resources as $class) {
            /** @var \Halogen\Resource<Model> $resource */
            $resource = app($class);
            if ($resource->model() === $model) {
                return $resource;
            }
        }

        throw new LogicException("featureScope() of the [feature-flags] plugin names {$model}, which no resource of the panel lists. Add one, whose policy says whom the user may find.");
    }
}
