<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelDefinition;
use Illuminate\Http\Request;
use Illuminate\View\View;

/** @internal */
final readonly class RootView
{
    public function __construct(private Request $request, private PanelDefinition $panel, private Bundle $bundle) {}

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
            // The app draws no page before it has its messages.
            'preloads' => [SharedPanel::catalogUrl($this->panel, $catalog), ...$this->bundle->preloads($page['component'])],
            'prefetches' => $this->bundle->prefetches($page['component']),
        ]);
    }
}
