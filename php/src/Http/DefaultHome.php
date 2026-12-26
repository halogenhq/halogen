<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Authorization\AbilityNames;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\HiddenResource;
use Halogen\Schema\HomeGuide;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Support\Str;

/**
 * What the home of a panel without a dashboard says beside the menu that every page has.
 *
 * @internal
 */
final readonly class DefaultHome
{
    public function __construct(
        private Application $app,
        private PanelDefinition $panel,
        private PanelResources $resources,
        private ResourceAccess $access,
        private AbilityNames $abilities,
    ) {}

    /** @return array{guide?: HomeGuide, hiddenResources?: non-empty-list<HiddenResource>} */
    public function props(): array
    {
        if ($this->panel->resources === []) {
            return ['guide' => $this->guide()];
        }
        $hidden = $this->app->hasDebugModeEnabled() ? $this->hidden() : [];

        return $hidden === [] ? [] : ['hiddenResources' => $hidden];
    }

    private function guide(): HomeGuide
    {
        $panel = $this->panel->id === 'admin' ? '' : " --panel={$this->panel->id}";

        return new HomeGuide(
            accessFile: 'app/Providers/'.Str::studly($this->panel->id).'PanelProvider.php',
            dashboardCommand: "php artisan make:halogen-dashboard Overview --home{$panel}",
            docsUrl: 'https://halogenhq.dev/php/docs/0.x/getting-started/quickstart',
            resourceCommand: "php artisan make:halogen-resource Product{$panel}",
            isLocal: $this->app->isLocal() ?: Absent::Property,
        );
    }

    /** @return list<HiddenResource> Those that the menu would list for a user whom their policies let in. */
    private function hidden(): array
    {
        $hidden = array_filter($this->resources->all(), fn (Resource $resource): bool => $resource->isPlaced() && $resource->hasNavigation() && ! $this->access->allows($resource, 'viewAny'));

        return array_map(fn (Resource $resource): HiddenResource => new HiddenResource(
            $resource->navigationLabel(),
            Str::afterLast($this->abilities->decider('viewAny', $resource->model()), '\\'),
        ), array_values($hidden));
    }
}
