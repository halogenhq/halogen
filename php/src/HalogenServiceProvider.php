<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Console\ActionMakeCommand;
use Halogen\Console\InstallCommand;
use Halogen\Console\ResourceMakeCommand;
use Halogen\Console\UserMakeCommand;
use Halogen\Http\RootView;
use Illuminate\Support\Facades\View;
use Illuminate\Support\ServiceProvider;

final class HalogenServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        $this->loadViewsFrom(dirname(__DIR__).'/resources/views', 'halogen');
        View::composer('halogen::app', RootView::class);
        if ($this->app->runningInConsole()) {
            $this->commands([ActionMakeCommand::class, InstallCommand::class, ResourceMakeCommand::class, UserMakeCommand::class]);
            $this->publishes([dirname(__DIR__).'/stubs' => $this->app->basePath('stubs/halogen')], 'halogen-stubs');
        }
    }
}
