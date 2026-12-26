<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Appearance\BrandIcon;
use Halogen\PanelDefinition;
use Halogen\Theme;
use Illuminate\Http\Request;
use Illuminate\View\View;

/** @internal */
final readonly class RootView
{
    public function __construct(private Request $request, private PanelDefinition $panel, private Bundle $bundle, private AssetModules $modules, private PanelStylesheets $stylesheets) {}

    public function compose(View $view): void
    {
        /** @var array{component: string, props: array<string, mixed>} $page */
        $page = $view->getData()['page'];
        $catalog = Catalog::current();
        $look = $this->panel->look;
        $appearance = new Appearance($this->request, $look);
        // Only a plugin's module waits for a page that shows it.
        $shown = new ShownComponents($page['component'], $this->modules->hasOnDemand() ? (array) json_decode(json_encode($page['props'], JSON_THROW_ON_ERROR), true) : []);

        $paint = new FirstPaint($page['component'], $page['props'], $catalog);

        $view->with([
            'isDrawn' => ServerRendering::draws($this->panel, $page),
            'paint' => $paint,
            'login' => $paint->login($this->request),
            'locale' => $catalog->locale,
            'direction' => $catalog->message('layout.direction'),
            'appearance' => $appearance,
            'bundle' => $this->bundle,
            // It precedes each script and preload, which would resolve without it.
            'imports' => $this->modules->isEmpty() ? null : json_encode(['imports' => [...$this->bundle->sharedModules(), ...$this->modules->imports()]], JSON_THROW_ON_ERROR | JSON_HEX_TAG),
            'stylesheet' => $look->theme === null ? $this->bundle->versionedUrl('app.css') : PublicFile::versionedUrl($look->theme, public_path($look->theme)),
            'stylesheets' => $this->modules->stylesheets($shown),
            'ownStylesheets' => $this->stylesheets->urls(),
            'hasModulesToCome' => $this->modules->hasOnDemand(),
            'presets' => array_map(fn (Theme $theme): string => PublicFile::versionedUrl("/vendor/{$theme->id}/".Theme::STYLESHEET, "{$theme->directory}/".Theme::STYLESHEET), array_values($look->presets)),
            'look' => $look,
            'favicon' => $look->favicon ?? BrandIcon::url($this->panel->brand()),
            'css' => $look->css(),
            'manifest' => $look->hasManifest ? route("halogen.{$this->panel->id}.manifest", absolute: false) : null,
            // The app draws no page before it has its messages.
            'preloads' => [SharedPanel::catalogUrl($this->panel, $catalog), ...$this->bundle->preloads($page['component']), ...$this->modules->preloads($shown)],
            'reloads' => DevServer::url() !== null,
            'prefetches' => $this->bundle->prefetches($page['component']),
        ]);
    }
}
