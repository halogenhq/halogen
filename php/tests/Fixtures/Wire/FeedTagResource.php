<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Tests\Fixtures\Newsroom\TagResource;
use Halogen\Tests\Fixtures\Plugins\Redirects;

/** What a plugin opens to the API, under the slug that the plugin's own settings give. */
final class FeedTagResource extends TagResource
{
    public function __construct(private readonly Redirects $plugin) {}

    public function slug(): string
    {
        return "{$this->plugin->id()}-tags";
    }

    public function api(Columns $tag): ApiAccess
    {
        return ApiAccess::read();
    }
}
