<?php

declare(strict_types=1);

namespace Halogen\Attributes;

use Attribute;

/** The place of a resource, a page or a cluster in the panel's URLs. A `slug()` method wins over it. */
#[Attribute(Attribute::TARGET_CLASS)]
final readonly class Slug
{
    public function __construct(public string $slug) {}
}
