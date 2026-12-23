<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\ServiceProvider;
use InvalidArgumentException;

final class RedirectsServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->mergeConfigFrom(__DIR__.'/../config/redirects.php', 'redirects');
    }

    public function boot(): void
    {
        $path = config()->string('redirects.post_path');
        if (preg_match('~^/([^?#]*/)?$~D', $path) !== 1) {
            throw new InvalidArgumentException("REDIRECTS_POST_PATH [{$path}] is no path that ends before a post's slug, such as /posts/.");
        }
        $this->loadMigrationsFrom(__DIR__.'/../database/migrations');
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
        $this->publishes([__DIR__.'/../config/redirects.php' => config_path('redirects.php')], 'redirects-config');
        $post = config('redirects.post_model');
        if (is_string($post) && is_subclass_of($post, Model::class)) {
            $post::observe(RenamedPosts::class);
        }
    }
}
