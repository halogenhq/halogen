<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\RecordLink;
use Illuminate\Database\Eloquent\Model;

/** A record that a flag has a value for, which the user may view. */
final readonly class Holder
{
    /** @param class-string<Model> $model */
    public function __construct(public string $model, public string $key, public RecordLink $link) {}
}
