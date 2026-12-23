<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelDefinition;
use Illuminate\Http\Request;
use Illuminate\View\View;

/** @internal */
final readonly class RootView
{
    public function __construct(private Request $request, private PanelDefinition $panel, private Bundle $bundle, private AssetModules $modules, private PanelStylesheets $stylesheets) {}

    public function compose(View $view): void
    {
        /** @var array{component: string} $page */
        $page = $view->getData()['page'];
        $catalog = Catalog::current();

        $view->with([
            'locale' => $catalog->locale,
            'direction' => $catalog->message('layout.direction'),
            'appearance' => new Appearance($this->request),
            'bundle' => $this->bundle,
            // It precedes each script and preload, which would resolve without it.
            'imports' => $this->modules->isEmpty() ? null : json_encode(['imports' => $this->bundle->sharedModules()], JSON_THROW_ON_ERROR | JSON_HEX_TAG),
            'stylesheets' => [...$this->modules->stylesheets(), ...$this->stylesheets->urls()],
            // The app draws no page before it has its messages.
            'preloads' => [SharedPanel::catalogUrl($this->panel, $catalog), ...$this->bundle->preloads($page['component']), ...$this->modules->preloads()],
            'prefetches' => $this->bundle->prefetches($page['component']),
        ]);
    }
}
