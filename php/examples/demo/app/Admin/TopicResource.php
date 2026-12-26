<?php

declare(strict_types=1);

namespace App\Admin;

use Halogen\Attributes\Navigation;
use Halogen\Schema\Icon;
use Halogen\Tags\TagResource;

/** The meetups' topics, which the editors name in English and Vietnamese for both titles. */
#[Navigation(icon: Icon::Tags, group: Desk::Events, sort: 4)]
final class TopicResource extends TagResource
{
    protected ?string $type = 'topic';
}
