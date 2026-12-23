<?php

declare(strict_types=1);

namespace Halogen;

/** An enum whose cases have labels of their own. Without it, the case `InReview` is "In review". */
interface HasLabel
{
    public function label(): string;
}
