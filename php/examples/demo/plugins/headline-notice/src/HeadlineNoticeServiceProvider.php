<?php

declare(strict_types=1);

namespace Halogen\HeadlineNotice;

use Illuminate\Support\ServiceProvider;
use InvalidArgumentException;

final class HeadlineNoticeServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->mergeConfigFrom(__DIR__.'/../config/headline-notice.php', 'headline-notice');
    }

    public function boot(): void
    {
        $path = config()->string('headline-notice.post_path');
        if (preg_match('~^/([^?#]*/)?$~D', $path) !== 1) {
            throw new InvalidArgumentException("HEADLINE_NOTICE_POST_PATH [{$path}] isn't a path that ends before a post's slug, such as /read/.");
        }
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
        $this->publishes([__DIR__.'/../config/headline-notice.php' => config_path('headline-notice.php')], 'headline-notice-config');
    }
}
