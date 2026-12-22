<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Http\RootView;
use Illuminate\Support\Facades\View;
use Illuminate\Support\ServiceProvider;

final class HalogenServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        $this->loadViewsFrom(dirname(__DIR__).'/resources/views', 'halogen');
        View::composer('halogen::app', RootView::class);
    }
}
