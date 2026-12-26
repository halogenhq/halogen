<?php

declare(strict_types=1);

namespace Halogen\Tags\Tests;

use Halogen\Tags\TagResource;

final class TopicResource extends TagResource
{
    protected ?string $type = 'topic';
}
